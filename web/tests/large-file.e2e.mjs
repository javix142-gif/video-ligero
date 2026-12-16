import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";
import { chromium } from "playwright";

const fixture = process.argv[2];
if (!fixture) throw new Error("Indica la ruta del MP4 disperso de 3 GB.");
const executable = process.platform === "win32" ? "npx.cmd" : "npx";
const server = spawn(executable, ["vite", "preview", "--host", "127.0.0.1", "--port", "4173", "--strictPort"], {
  stdio: "ignore",
  windowsHide: true
});
let browser;
try {
  let ready = false;
  for (let attempt = 0; attempt < 60; attempt++) {
    try {
      const response = await fetch("http://127.0.0.1:4173/");
      if (response.ok) { ready = true; break; }
    } catch {}
    await delay(500);
  }
  if (!ready) throw new Error("Vite preview no inició.");
  browser = await chromium.launch({ headless: true, args: ["--no-sandbox", "--disable-dev-shm-usage"] });
  const context = await browser.newContext({ acceptDownloads: true });
  const page = await context.newPage();
  page.setDefaultTimeout(240_000);
  const pageErrors = [];
  const consoleErrors = [];
  const failedRequests = [];
  page.on("pageerror", error => pageErrors.push(error.message));
  page.on("console", message => { if (message.type() === "error") consoleErrors.push(message.text()); });
  page.on("requestfailed", request => failedRequests.push(request.url()+" :: "+request.failure()?.errorText));

  await page.goto("http://127.0.0.1:4173/");
  const resources = await page.evaluate(async () => Promise.all(["./ffmpeg/ffmpeg-core.js","./ffmpeg/ffmpeg-core.wasm"].map(async path => {
    try {
      const response = await fetch(path, { method: "HEAD" });
      return { path, status: response.status, type: response.headers.get("content-type"), length: response.headers.get("content-length") };
    } catch (error) { return { path, error: error.message }; }
  })));
  await page.locator("#loadEngineBtn").click();
  await page.waitForFunction(() => {
    const status = document.getElementById("engineStatus").textContent;
    return document.getElementById("loadEngineBtn").textContent === "Motor cargado" || status.includes("No se pudo cargar");
  }, null, { timeout: 60_000 });
  const engineStatus = await page.locator("#engineStatus").textContent();
  const engineMessage = await page.locator("#message").textContent();
  if (!engineStatus.includes("Motor cargado")) {
    throw new Error("FFmpeg no se inicializó. Estado: "+engineStatus+" Mensaje: "+engineMessage+" Recursos: "+JSON.stringify(resources)+" Consola: "+consoleErrors.join(" | ")+" Solicitudes: "+failedRequests.join(" | ")+" Errores: "+pageErrors.join(" | "));
  }
  await page.locator("#fileInput").setInputFiles(fixture);
  await page.waitForFunction(() => document.getElementById("engineStatus").textContent.includes("Video analizado"), null, { timeout: 180_000 });

  const fileMeta = await page.locator("#fileMeta").textContent();
  assert.match(fileMeta, /3\.00 GB/);
  assert.match(await page.locator("#fileName").textContent(), /video-3gb\.mp4/i);

  await page.locator('.mode-tab[data-mode="split"]').click();
  await page.locator("#splitParts").selectOption("2");
  await page.locator("#startBtn").click();
  await page.waitForFunction(() => !document.getElementById("resultsPanel").hidden &&
    document.querySelectorAll("#resultFiles .download-button").length === 2, null, { timeout: 120_000 });

  for (let remaining = 1; remaining >= 0; remaining--) {
    const [download] = await Promise.all([
      page.waitForEvent("download", { timeout: 120_000 }),
      page.locator("#resultFiles .download-button").first().click()
    ]);
    assert.equal(await download.failure(), null);
    assert.match(download.suggestedFilename(), /_parte_/);
    try {
      await page.waitForFunction(expected => document.querySelectorAll("#resultFiles .download-button").length === expected,
        remaining, { timeout: 30_000 });
    } catch (error) {
      const state = await page.evaluate(() => ({
        count: document.querySelectorAll("#resultFiles .download-button").length,
        buttons: [...document.querySelectorAll("#resultFiles .download-button")].map(button => ({ text: button.textContent, disabled: button.disabled })),
        summary: document.getElementById("resultSummary").textContent,
        message: document.getElementById("message").textContent,
        progress: document.getElementById("progressStatus").textContent
      }));
      throw new Error("La interfaz no avanzó después de descargar una parte: "+JSON.stringify(state)+" Consola: "+consoleErrors.join(" | ")+" Errores: "+pageErrors.join(" | "));
    }
  }

  await page.locator('.mode-tab[data-mode="compress"]').click();
  await page.locator('.level-option[data-percent="75"]').click();
  await page.locator("#startBtn").click();
  await page.waitForFunction(() => !document.getElementById("resultsPanel").hidden &&
    document.querySelectorAll("#resultFiles .download-button").length === 1, null, { timeout: 180_000 });
  const [compressed] = await Promise.all([
    page.waitForEvent("download", { timeout: 120_000 }),
    page.locator("#resultFiles .download-button").first().click()
  ]);
  assert.equal(await compressed.failure(), null);
  assert.match(compressed.suggestedFilename(), /_reducido_75\.mp4$/i);
  assert.deepEqual(pageErrors, []);
  process.stdout.write("PASS: Chromium cargó, analizó, dividió y comprimió el MP4 disperso de 3 GB mediante WORKERFS.\n");
} finally {
  if (browser) await browser.close();
  server.kill();
}
