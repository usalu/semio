import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, parse, resolve } from "node:path";
import { build } from "esbuild";
import { unzipSync } from "fflate";
import { chromium } from "playwright";

const tender = resolve("✏️s/🔌️plugins/📑️tender");
const generated = new URL("./🗑️generated/uniform-native/", import.meta.url);
const fixture = JSON.parse(await readFile(resolve(tender, "🧪️tests/sia-vat.json")));
const base = JSON.parse(await readFile(resolve(tender, "🗿️artifacts/🧪️exchange", fixture.base)));
const files = (name) => new URL(name, generated);
const baseline = (rates) => {
  const document = structuredClone(base);
  const positions = document.items.filter(({ kind }) => kind === "item");
  assert.equal(positions.length, rates.length);
  for (const [index, position] of positions.entries()) {
    if (rates[index] !== null) position.tax = rates[index];
  }
  return document;
};

const round = (numerator, denominator) =>
  numerator < 0n ? -round(-numerator, denominator) : (numerator + denominator / 2n) / denominator;

function verifyWire(bytes, tax, grossCents) {
  const records = new TextDecoder().decode(bytes).split("\r\n");
  const conditions = records.filter((row) => row[0] === "C" && row.slice(4, 7) === "203");
  assert.equal(conditions.length, tax === 0 ? 0 : 1);
  const rate = conditions.length ? BigInt(conditions[0].slice(74, 81)) : 0n;
  assert.equal(Number(rate), Math.round(tax * 100));
  const net = records
    .filter((row) => row[0] === "G" && row[41] === "6")
    .reduce((sum, row) => sum + round(BigInt(row.slice(44, 58)) * BigInt(row.slice(61, 74)), 1000n), 0n);
  assert.equal(Number(net + round(net * rate, 10000n)), grossCents);
}

const bundle = await build({
  absWorkingDir: parse(tender).root,
  entryPoints: [resolve(tender, "formats/sia.ts")],
  platform: "browser",
  format: "iife",
  globalName: "sia",
  bundle: true,
  write: false,
  plugins: [{ name: "workspace-imports", setup(build) {
    build.onResolve({ filter: /.*/ }, ({ path, importer }) => ({
      path: importer ? createRequire(importer).resolve(path) : path,
      namespace: "workspace",
    }));
    build.onLoad({ filter: /.*/, namespace: "workspace" }, async ({ path }) => ({
      contents: await readFile(path),
      loader: extname(path).slice(1),
    }));
  } }],
});
const server = createServer(({ url }, response) => {
  if (url === "/codec.js") {
    response.writeHead(200, { "content-type": "application/javascript" }).end(bundle.outputFiles[0].contents);
  } else {
    response.writeHead(200, { "content-type": "text/html" }).end('<!doctype html><script src="/codec.js"></script>');
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");

let browser;
try {
  browser = await chromium.launch({ channel: process.env.CHROME_CHANNEL || "chrome" });
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  for (const [index, { rates, tax, grossCents }] of fixture.cases.entries()) {
    const document = baseline(rates);
    const wire = await readFile(files(`rust-${index}.e1s`));
    verifyWire(wire, tax, grossCents);
    const packaging = [`rust-${index}.crbx`, `rust-${index}-revision.crbx`];
    const archives = await Promise.all(packaging.map(async (name) => {
      const archive = await readFile(files(name));
      const member = unzipSync(archive)["SIAFILE.e1s"];
      assert.deepEqual(Buffer.from(member), wire);
      return [...archive];
    }));
    const result = await page.evaluate(async ({ document, wire, archives }) => {
      const reopened = await Promise.all(archives.map((archive) => sia.readCrbx(Uint8Array.from(archive))));
      return {
        projected: sia.readSiaBytes(Uint8Array.from(wire)),
        browserWire: sia.writeSia(document),
        browserArchive: [...sia.writeCrbx(document)],
        reopened,
      };
    }, { document, wire: [...wire], archives });
    assert.deepEqual(result.projected, { ...base, tax });
    assert.deepEqual(result.reopened, [document, document]);
    assert.deepEqual(Buffer.from(result.browserWire), wire);
    const browserArchive = Uint8Array.from(result.browserArchive);
    assert.deepEqual(Buffer.from(unzipSync(browserArchive)["SIAFILE.e1s"]), wire);
    await writeFile(files(`browser-${index}.crbx`), browserArchive);
  }
  console.log("Chromium, Rust and independent fflate ZIP and integer E1S checks agreed for every VAT case.");
} finally {
  await browser?.close();
  await new Promise((resolve) => server.close(resolve));
}
