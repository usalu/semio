import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { gunzipSync, gzipSync } from "node:zlib";
import { encodePackValue } from "@semio-tech/framework/packs";
import { stageKeyDigestV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { viteStorageLayoutV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🟦️.ts";
import { repositoryCachePartitionRootV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import projection from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🧪️tests/🔣️projection.json" with { type: "json" };
import original from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🧫️fixtures/🔣️.json" with { type: "json" };
import cases from "./fixtures/cad-raw-roster-cases.json" with { type: "json" };
import { openCadRawBrowserExportV1 } from "./verify-cad-raw-browser-export.ts";

const generated = resolve(import.meta.dirname, "../🗑️generated");
const owner = "os-dev:local-site:cad:react";
const componentId = "cad-extension-spatial-shape";
const base = "semio_s_plugin_cad_spatial_shape_component";
const wasm = Buffer.of(0, 97, 115, 109, 1, 0, 0, 0);
const core = base + ".core.wasm";
const route = "🧩️extension-modules/🔷️cad-extension-spatial-shape/";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const receipt = Buffer.from("independently validated model receipt");
const sources = Buffer.from("independently validated source rows");
const descriptor = Buffer.from(projection.model.replaceAll(projection.pluginId, componentId));
const pack = encodePackValue(JSON.parse(descriptor.toString("utf8")));
const model = {componentId, sha256: "a".repeat(64), evidence: {receipt, sources, descriptor, pack}};

test.each(cases)("$id", async row => {
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "vr-"));
  const root = join(dir, "r");
  const workspace = dir;
  const source = viteStorageLayoutV1(repositoryCachePartitionRootV1(workspace, "products"), "release", owner).output;
  try {
    const transpile = structuredClone(original);
    transpile.optimization = "omitted";
    transpile.componentReceiptSha256 = sha(receipt);
    transpile.rawComponentSha256 = model.sha256;
    transpile.optimized = [];
    transpile.transpile.key.tools.base = base;
    transpile.transpile.digest = stageKeyDigestV1(transpile.transpile.key);
    const coreBytes = row.mutation === "wasm" ? Buffer.alloc(8) : wasm;
    const compressed = gzipSync(coreBytes);
    expect(WebAssembly.validate(gunzipSync(compressed))).toBe(row.mutation !== "wasm");
    transpile.transpile.files = [{path: core, bytes: coreBytes.length, sha256: row.mutation === "raw" ? "0".repeat(64) : sha(coreBytes)}];
    const files = new Map<string, Uint8Array>([
      ["index.html", Buffer.from("<body></body>")],
      [route + "🧾️receipt.json", receipt],
      [route + "🧾️sources.json", row.mutation === "foreign-sources" ? Buffer.from("unrelated") : sources],
      [route + "🔣️.json", Buffer.from(projection.browser.replaceAll(projection.pluginId, componentId))],
      [route + "🛂️.descriptor.semio", pack],
      [route + "🧾️transpile.json", Buffer.from(JSON.stringify(transpile))],
      [route + "🌉️bridge.js", Buffer.from("export const bridge = true")],
      [route + base + ".js", Buffer.from(`getCoreModule("${row.mutation === "binding" ? "wrong.core.wasm.gz.bin" : core + ".gz.bin"}")`)],
      [route + core + ".gz.bin", compressed],
    ]);
    if (row.mutation === "sources") files.delete(route + "🧾️sources.json");
    const rows = [...files].sort(([a], [b]) => Buffer.from(a).compare(Buffer.from(b))).map(([path, bytes]) => ({path, size: bytes.length, sha256: sha(bytes)}));
    if (row.mutation === "digest") rows[0]!.sha256 = "0".repeat(64);
    if (row.mutation === "duplicate") rows.splice(0, 0, rows[0]!);
    if (row.mutation === "extra") files.set("extra.txt", Buffer.from("unlisted"));
    for (const [name, bytes] of files) {
      const file = join(root, name);
      await mkdir(dirname(file), { recursive: true });
      await writeFile(file, bytes);
    }
    await writeFile(root + ".json", JSON.stringify({schema:"semio.browser-raw-export.v1",product:"cad",owner:row.mutation === "owner" ? "foreign" : owner,
      source: row.mutation === "route" ? root : source, output:root, files:rows}));
    const run = async () => {
      const opened = await openCadRawBrowserExportV1(workspace, root);
      const found = await opened.readComponent(row.mutation === "model" ? {...model, sha256: "b".repeat(64)} : model);
      if (row.mutation === "late") await writeFile(join(root,"index.html"),"changed");
      await opened.recheck();
      return found;
    };
    if (row.accepted) expect(await run()).toEqual([{path: core, bytes: wasm.length, sha256:sha(wasm)}]);
    else await expect(run()).rejects.toThrow();
  } finally { await rm(dir, {recursive:true,force:true}); }
});
