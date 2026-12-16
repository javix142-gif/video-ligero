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
  page.on("pageerror", error => pageErrors.push(error.message));

  await page.goto("http://127.0.0.1:4173/");
  await page.locator("#loadEngineBtn").click();
  await page.waitForFunction(() => document.getElementById("loadEngineBtn").textContent === "Motor cargado", null, { timeout: 120_000 });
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
    await page.waitForFunction(expected => document.querySelectorAll("#resultFiles .download-button").length === expected,
      remaining, { timeout: 120_000 });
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
