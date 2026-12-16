import { copyFile, open, stat } from "node:fs/promises";

const [source, destination, targetArg] = process.argv.slice(2);
const targetSize = Number(targetArg);
if (!source || !destination || !Number.isSafeInteger(targetSize) || targetSize <= 0) {
  throw new Error("Uso: node create-large-fixture.mjs <mp4-base> <mp4-salida> <bytes>");
}
const sourceInfo = await stat(source);
const freeBoxSize = targetSize - sourceInfo.size;
if (freeBoxSize < 16) throw new Error("El MP4 base es demasiado grande para el tamaño objetivo.");

await copyFile(source, destination);
const handle = await open(destination, "r+");
try {
  const header = Buffer.alloc(16);
  header.writeUInt32BE(1, 0);
  header.write("free", 4, 4, "ascii");
  header.writeBigUInt64BE(BigInt(freeBoxSize), 8);
  await handle.write(header, 0, header.length, sourceInfo.size);
  await handle.truncate(targetSize);
} finally {
  await handle.close();
}
const outputInfo = await stat(destination);
if (outputInfo.size !== targetSize) throw new Error("No se pudo crear el MP4 disperso con el tamaño exacto.");
process.stdout.write("MP4 disperso preparado: "+outputInfo.size+" bytes\n");
