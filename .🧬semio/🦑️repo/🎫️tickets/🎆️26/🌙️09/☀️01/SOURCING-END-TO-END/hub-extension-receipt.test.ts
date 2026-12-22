import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🧪️tests/🧫️fixtures/🔍️resolution/🔣️.json" with { type: "json" };
import cases from "./hub-extension-cases.json" with { type: "json" };
import { verifyMountedExtensions } from "./hub-extension-receipt.ts";

const ids = ["sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const generation = "a".repeat(64), hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
test("mounted extension receipts reject missing, mismatched and corrupted evidence", async () => {
  const files = new Map<string, Uint8Array>(), rows = ["sourcing", ...ids].map(id => {
    const entry = structuredClone(fixture.bundle.entry), manifest = JSON.parse(fixture.bundle.manifestUtf8);
    entry.pluginId = manifest.pluginId = id; entry.packageId = manifest.packageId = "semio:" + id;
    entry.extendsPluginId = id === "sourcing" ? null : "sourcing"; entry.dependencies = id === "sourcing" ? [] : ["sourcing"];
    const bytes = Buffer.from(JSON.stringify(manifest) + "\n"); entry.bundleSha256 = hash(bytes); entry.bundleByteLength = bytes.length;
    const base = "/" + entry.bundleSha256; files.set(base, bytes);
    for (const [path, hex] of Object.entries(fixture.bundle.contents)) files.set(base + "/" + path.split("/").map(encodeURIComponent).join("/"), Buffer.from(hex, "hex"));
    return entry;
  });
  const db = new Database(":memory:");
  const oracle = db.query(`select case when ?1 is null and ?2 is null and ?3=0 and ?4 is null then 1 else 0 end as valid`);
  try { for (const row of cases) {
    const result = oracle.get(row.omit, row.wrongParent, Number(row.wrongGeneration), row.corrupt) as {valid:number}; expect(Boolean(result.valid)).toBe(row.valid);
    const modules = structuredClone(rows).filter(entry => entry.pluginId !== row.omit);
    if (row.wrongParent) modules.find(entry => entry.pluginId === row.wrongParent)!.extendsPluginId = null;
    const corrupt = rows.find(entry => entry.pluginId === row.corrupt)?.bundleSha256;
    const get = async (path:string, maximum:number) => { const body = files.get(path); if (!body || body.length > maximum) throw Error("Missing mounted file"); if (corrupt && path.startsWith("/" + corrupt + "/") && path.includes(".wasm")) { const changed = Buffer.from(body); changed[0] = changed[0]! ^ 1; return changed; } return body; };
    const run = verifyMountedExtensions({schema:"semio.os.plugin-module-index/v1",generationId:row.wrongGeneration ? "b".repeat(64) : generation,modules}, generation, get);
    if (row.valid) expect((await run).map(claim => claim.pluginId)).toEqual(ids); else await expect(run).rejects.toThrow();
  }} finally { db.close(); }
});
