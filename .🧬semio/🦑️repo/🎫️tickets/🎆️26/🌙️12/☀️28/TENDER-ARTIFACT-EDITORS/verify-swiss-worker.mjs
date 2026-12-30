import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { once } from "node:events";
import { createRequire } from "node:module";
import { extname, parse, resolve } from "node:path";
import { build } from "esbuild";
import { chromium } from "playwright";

const directory = "✏️s/🔌️plugins/📑️tender/";
const work = new URL("./🗑️generated/swiss-wire/", import.meta.url);
const readJson = async (path) => JSON.parse(await readFile(directory + path, "utf8"));
const bundleWorker = () => build({
  absWorkingDir: parse(process.cwd()).root,
  entryPoints: [directory + "worker.ts"],
  bundle: true, write: false, format: "esm", platform: "browser",
  plugins: [{ name: "workspace-imports", setup(build) {
    build.onResolve({ filter: /.*/ }, ({ path, importer }) => ({
      path: importer ? createRequire(importer).resolve(path) : resolve(path), namespace: "workspace",
    }));
    build.onLoad({ filter: /.*/, namespace: "workspace" }, async ({ path }) => ({
      contents: await readFile(path), loader: extname(path).slice(1),
    }));
  } }],
});
const [baseline, reprice, edit, bundled] = await Promise.all([
  readJson("🗿️artifacts/🧪️exchange/sia-basic.expected.json"),
  readJson("🧪️tests/sia-reimport.json"),
  readJson("🧪️tests/sia-preservation.json"),
  bundleWorker(),
]);
const server = createServer((request, response) => {
  if (request.url === "/worker.js") {
    response.writeHead(200, { "content-type": "text/javascript" }).end(bundled.outputFiles[0].contents);
  } else {
    response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><title>Swiss wire control</title>");
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
let browser;
try {
  browser = await chromium.launch({ channel: process.env.CHROME_CHANNEL || "chrome" });
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  const job = async (type, options) => page.evaluate(({ type, options }) => new Promise((resolve, reject) => {
    const worker = new Worker("/worker.js", { type: "module" });
    worker.onmessage = ({ data: { error, result } }) => {
      worker.terminate();
      if (error) reject(new Error(error));
      else resolve(result instanceof Uint8Array ? Array.from(result) : result);
    };
    worker.onerror = (error) => {
      worker.terminate();
      reject(new Error(error.message));
    };
    if (type === "import") options.bytes = Uint8Array.from(options.bytes);
    if (type === "preserve") {
      options.file = new File([Uint8Array.from(options.bytes)], options.name);
      delete options.bytes;
    }
    worker.postMessage({ type, ...options });
  }), { type, options });
  await mkdir(work, { recursive: true });
  if (process.argv[2] === "native") {
    const name = "descriptive-revision.crbx";
    const bytes = Array.from(await readFile(new URL(`../swiss-native/${name}`, work)));
    const doc = {
      ...baseline, title: edit.projectTitle, client: reprice.client,
      commercial: ["The contract provides for a discount."],
    };
    Object.assign(doc.items[1], {
      id: "original-stable-id", code: "Unmapped position", quantity: reprice.quantity, price: reprice.nextPrice,
      title: edit.positionTitle, description: edit.description.join("\n"), unit: edit.unit,
    });
    const [reopened, format, warnings, , attachments] = await job("import", { bytes, name });
    assert.deepEqual(reopened, doc);
    assert.equal(format, "sia");
    assert.deepEqual(warnings, []);
    assert.equal(attachments, 1);
    assert.deepEqual(await job("preserve", { doc, bytes, name }), bytes);
    console.log("Chromium worker reopened the native Rust revision with the expected tender and reproduced its exact bytes on a no-op");
  }
  const variants = process.argv[2] === "native" ? [] : ["comment", "sidecar"];
  for (const variant of variants) {
    const template = baseline.items[1];
    const doc = {
      ...baseline, number: reprice.number, client: reprice.client.repeat(variant === "sidecar" ? 7000 : 1),
      commercial: ["Review the annex."],
      items: ["123.100.001", "456.100.001", "123.100.002", "01.03.004"].map((code, index) => ({
        ...template, code, id: `native-id-${index}`, title: `Native Position ${index}`, unit: "m²",
      })),
    };
    if (process.argv[2] === "fixture") {
      const bytes = await job("export", { doc, format: "sia", de: true });
      await writeFile(new URL(`${variant}-original.crbx`, work), Uint8Array.from(bytes));
      continue;
    }
    const name = `${variant}-foreign.crbx`;
    const bytes = Array.from(await readFile(new URL(name, work)));
    Object.assign(doc.items[2], { quantity: reprice.quantity, price: reprice.price });
    const [imported, format, warnings, , attachments] = await job("import", { bytes, name });
    assert.deepEqual(imported, doc);
    assert.equal(format, "sia");
    assert.deepEqual(warnings, []);
    assert.equal(attachments, 1);
    assert.deepEqual(await job("preserve", { doc, bytes, name }), bytes);
    doc.title = edit.projectTitle;
    Object.assign(doc.items[2], { title: edit.positionTitle, description: edit.description.join("\n"), unit: edit.unit });
    const published = await job("preserve", { doc, bytes, name });
    const reopened = await job("import", { bytes: published, name });
    assert.deepEqual(reopened[0], doc);
    assert.deepEqual(reopened[2], []);
    assert.equal(reopened[4], 1);
    await writeFile(new URL(`${variant}-edited.crbx`, work), Uint8Array.from(published));
    console.log(`${variant}: Chromium worker imported the foreign bid and preserved and reopened the descriptive edit`);
  }
} finally {
  await browser?.close();
  await new Promise((resolve) => server.close(resolve));
}
