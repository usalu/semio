import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync, gunzipSync } from "node:zlib";
import Ajv from "ajv";

const here = dirname(fileURLToPath(import.meta.url));
const read = name => JSON.parse(readFileSync(join(here, name), "utf8"));
const fixtures = read("cad-native-core-format.json");
assert.equal(new Ajv({ strict: true }).validate(read("cad-native-core-format.schema.json"), fixtures), true);
const components = read("cad-release-components.json");
const raw = Buffer.from(fixtures.wasm, "hex");
const gzip = gzipSync(raw);
assert.deepEqual(gunzipSync(gzip), raw);
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const row = bytes => ({ bytes: bytes.length, sha256: sha(bytes) });
const release = "135790abcdef";
const prefix = `r/${release}`;
const generated = join(here, "../🗑️generated");
mkdirSync(generated, { recursive: true });
const staging = mkdtempSync(join(generated, "gzip-"));

function addCore(rows, files, pluginId, test) {
  const component = components[pluginId];
  const base = component.package.replaceAll("-", "_");
  const primary = `${base}.core.wasm`;
  const route = component.extends ? "🧩️extension-modules" : "🔌️plugin-modules";
  const directory = `${prefix}/${route}/${component.directory}`;
  const encoded = test.format !== "legacy";
  const name = `${directory}/${primary}${encoded ? ".gz.bin" : ""}`;
  const compressed = test.mutation === "truncated" ? gzip.subarray(0, -4)
    : test.mutation === "trailing" ? Buffer.concat([gzip, gzip]) : gzip;

  if (encoded) {
    const componentReceipt = JSON.stringify({
      schema: "semio.plugin.component-receipt/v1", pluginId,
      packageId: test.mutation === "package" ? "semio:unrelated" : component.packageId,
      wasmSha256: sha(raw), profile: "release",
    });
    const optimized = test.mutation === "optimized";
    const original = optimized ? row(Buffer.concat([raw, Buffer.of(0)])) : row(raw);
    const proof = {
      version: 1, profile: "release", optimization: optimized ? "applied" : "omitted",
      componentReceiptSha256: sha(componentReceipt), rawComponentSha256: sha(raw),
      transpile: { key: { tools: { base } }, files: [{ path: primary, ...original }] },
      optimized: optimized ? [{ core: primary, observation: {
        key: { inputs: { core: original.sha256 } }, files: [{ path: "core.wasm", ...row(raw) }],
      } }] : [],
    };
    if (test.mutation === "raw-hash") proof.transpile.files[0].sha256 = "0".repeat(64);
    rows.set(`${directory}/🧾️receipt.json`, componentReceipt);
    if (test.mutation !== "provenance") rows.set(`${directory}/🧾️transpile.json`, JSON.stringify(proof));
  }

  if (test.format === "encoded-file") {
    rows.set(name, compressed);
    if (test.mutation === "alternate") rows.set(`${directory}/${primary}`, raw);
    if (test.mutation === "extra-core") rows.set(`${directory}/${base}.core4.wasm.gz.bin`, gzip);
    return;
  }
  const parts = [compressed.subarray(0, 7), compressed.subarray(7)].map(bytes => {
    const path = `${prefix}/semio-parts/${sha(bytes)}.gzpart`;
    rows.set(path, bytes);
    return { path: "/" + path, bytes: bytes.length };
  });
  const split = {
    path: "/" + name, type: encoded ? "application/octet-stream" : "application/wasm",
    load: test.mutation === "load" ? "startup" : test.load, ...row(encoded ? compressed : raw), parts,
    ...(encoded && { encoding: test.mutation === "encoding" ? "gzip" : "identity" }),
  };
  if (test.mutation === "manifest-hash") split.sha256 = "0".repeat(64);
  if (test.mutation === "part-roster") split.parts[0].bytes++;
  files.push(split);
  if (test.mutation === "duplicate") files.push(split);
}

try {
  const roster = [];
  for (const test of fixtures.cases) {
    const folder = join(staging, test.id);
    const entry = `${prefix}/assets/entry.js`;
    const html = `<script src="/${entry}"></script>`;
    const rows = new Map([["index.html", html], ["404.html", html], [".nojekyll", ""], [entry, ""]]);
    const files = [];
    const ext = test.load === "on-demand";
    if (ext) {
      addCore(rows, files, "cad", { format: "legacy", load: "startup" });
      for (const id of Object.keys(components).filter(id => id !== "cad")) {
        addCore(rows, files, id, id === "cad-extension-spatial-shape" ? test : { format: "legacy", load: test.load });
      }
    } else {
      addCore(rows, files, "cad", test);
    }
    rows.set("semio-site.json", JSON.stringify({ version: 1, release, documentStorage: "application", entries: ["/" + entry], files }));
    rows.set(".static-site.json", JSON.stringify({
      version: 1, release, host: "cad.semio-tech.com",
      files: [...rows].map(([path, bytes]) => ({ path, ...row(Buffer.from(bytes)) })),
    }));
    rows.set("CNAME", "cad.semio-tech.com\n");
    for (const [path, bytes] of rows) {
      const file = join(folder, path);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, bytes);
    }
    const exact = join(staging, `${test.id}.wasm`);
    writeFileSync(exact, test.mutation === "source" ? Buffer.alloc(raw.length) : raw);
    roster.push({ folder, source: ext ? null : exact, extensions: ext });
  }

  const check = [
    "import json, runpy, sys, zlib",
    "from pathlib import Path",
    "verify=runpy.run_path(sys.argv[1])['verify']",
    "results=[]",
    "for case in json.load(open(sys.argv[2])):",
    " try: results.append(verify(Path(case['folder']), Path(case['source']) if case['source'] else None, require_extensions=case['extensions']))",
    " except (ValueError, KeyError, zlib.error) as error: results.append(str(error))",
    "print(json.dumps(results))",
  ].join("\n");
  const cases = join(staging, "cases.json");
  writeFileSync(cases, JSON.stringify(roster));
  const result = spawnSync("repo", ["tools", "exec", "--light", "python", "--", "-I", "-c", check,
    join(here, "verify-cad-native-site.py"), cases], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr + result.stdout);
  const observed = JSON.parse(result.stdout.split("\n").find(line => line.startsWith("[")));
  assert.equal(observed.length, fixtures.cases.length);
  for (const [index, test] of fixtures.cases.entries()) {
    const found = observed[index];
    assert.equal(typeof found === "object", test.accepted, `${test.id}: ${JSON.stringify(found)}`);
    if (test.accepted) {
      const proof = test.load === "on-demand" ? found.extensions["cad-extension-spatial-shape"] : found.core;
      assert.deepEqual(proof, { ...row(gunzipSync(gzip)), parts: test.format === "encoded-file" ? 0 : 2 }, test.id);
    }
  }
  console.log(`Verified ${observed.length} CAD core format cases against Node gzip and SHA-256`);
} finally {
  rmSync(staging, { recursive: true, force: true });
}
