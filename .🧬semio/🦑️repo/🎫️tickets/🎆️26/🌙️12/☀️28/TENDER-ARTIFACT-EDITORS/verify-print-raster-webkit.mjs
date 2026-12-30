import { strict as assert } from "node:assert";
import { readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { stripTypeScriptTypes } from "node:module";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const dir = "✏️s/🔌️plugins/📑️tender/formats/";
const fixture = JSON.parse(readFileSync(dir + "tests/print-raster.json", "utf8"));
const scripts = new Map([
  ...["print-raster.ts", "raster-source.ts"].map((name) => ["/" + name, stripTypeScriptTypes(readFileSync(dir + name, "utf8"))]),
  ["/worker.js", `import { printRaster } from './print-raster.ts';
    self.onmessage = async ({ data: { name, position, base64 } }) => {
      try {
        const bytes = Uint8Array.from(atob(base64), (value) => value.charCodeAt(0));
        const result = await printRaster({name, position, bytes});
        const jpeg = await new Blob([result.jpeg]).arrayBuffer();
        self.postMessage({ width: result.width, height: result.height, jpeg: [...new Uint8Array(jpeg)] });
      } catch (error) { self.postMessage({ error: error.message }); }
    };`],
  ["/probe.js", `const cases = ${JSON.stringify(fixture.cases)};
    const worker = new Worker("/worker.js", {type:"module"});
    try {
      const results = [];
      for (const [position, { name, bytes }] of cases.entries()) {
        const result = await new Promise((resolve, reject) => {
          worker.onmessage = (event) => resolve(event.data);
          worker.onerror = (error) => reject(Error(error.message));
          worker.postMessage({ name, position, base64: bytes });
        });
        results.push(result);
      }
      window.webkit.messageHandlers.result.postMessage(results);
    } catch (error) { window.webkit.messageHandlers.result.postMessage({error: error.message }); }
    finally { worker.terminate(); }`],
]);
const server = createServer((req, res) => {
  if (scripts.has(req.url)) res.writeHead(200, {
    "content-type": "text/javascript",
    "content-security-policy": "default-src 'none'; script-src 'self'; connect-src 'none'; img-src blob:; worker-src 'self'",
  }).end(scripts.get(req.url));
  else res.writeHead(200, { "content-type": "text/html" }).end('<!doctype html><script type="module" src="/probe.js"></script>');
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
try {
  const script = fileURLToPath(new URL("./verify-print-raster-webkit.swift", import.meta.url));
  const child = spawn("swift", [script, `http://127.0.0.1:${server.address().port}`], { stdio: ["ignore", "pipe", "inherit"] });
  let raw = "";
  child.stdout.on("data", (chunk) => { raw += chunk.toString(); });
  const result = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code) => code ? reject(Error(raw.trim())) : resolve(raw.trim()));
  });
  const rows = JSON.parse(result);
  assert.equal(rows.length, fixture.cases.length, JSON.stringify(rows));
  for (const [index, value] of rows.entries()) {
    const sample = fixture.cases[index];
    assert.equal(value.error, undefined, sample.name);
    assert.deepEqual([value.width, value.height], [sample.width, sample.height], sample.name);
    const jpeg = Buffer.from(value.jpeg);
    const actual = await sharp(jpeg).raw().toBuffer();
    const reference = await sharp(Buffer.from(sample.bytes, "base64")).autoOrient().flatten({ background: "white" }).raw().toBuffer();
    for (const x of [3, sample.width - 4]) for (const y of [3, sample.height - 4]) {
      const offset = (y * sample.width + x) * 3;
      for (let c = 0; c < 3; c++) assert.ok(Math.abs(actual[offset + c] - reference[offset + c]) <= 20, sample.name);
    }
    if (process.env.TENDER_PRINT_RASTER_OUTPUT) writeFileSync(process.env.TENDER_PRINT_RASTER_OUTPUT + "/system-webkit-" + index + ".jpg", jpeg);
  }
  console.log("System WebKit worker matched all " + rows.length + " Sharp orientation and opacity references.");
} finally {
  await new Promise((resolve) => server.close(resolve));
}
