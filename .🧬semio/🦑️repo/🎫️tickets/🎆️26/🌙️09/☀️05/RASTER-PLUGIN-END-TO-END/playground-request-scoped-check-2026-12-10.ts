import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const root = process.cwd();
const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev";
const mod = await import(pathToFileURL(resolve(root, base, "🌱️birth/📨️playground-request/🟦️.ts")).href);
const cut = await import(pathToFileURL(resolve(root, base, "📸️cut/🟦️.ts")).href);
const raster = await Bun.file(resolve(root, base, "🌱️birth/🧪️tests/🔣️raster-cut.json")).json();
const cad = await Bun.file(resolve(root, base, "📸️cut/🧪️tests/cad-child.json")).json();
const db = new Database(":memory:");
for (const row of raster.cases) {
 const a = row.argv, tail = a.slice(5), flag = tail.at(-1) ?? "", digest = flag.startsWith("--source-cut=") ? flag.slice(13) : undefined, emitter = tail[0] === "--published-emitter" ? tail[1] : undefined;
 const oracle = db.query("select ?1 in ('react','wgpu') and ?2='prototype' and (?3='--source-cut' or (substr(?3,1,13)='--source-cut=' and length(substr(?3,14))=64 and substr(?3,14) not glob '*[^0-9a-f]*')) and ?4=0 and (?5=0 or ?1='react') as valid").get(a[3],a[4],flag,Number(tail.includes("--fresh-lane")),Number(emitter !== undefined)) as any;
 assert.equal(Boolean(oracle.valid), row.valid);
 const actual = mod.rootDevPlaygroundRequestV1(a);
 assert.equal(Boolean(actual), row.valid);
 if (actual && digest) assert.equal(actual.sourceCutDigest, digest);
}
const pin = ["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":");
for (const row of cad.cases) {
 const flag = row.cut === "digest" ? "--source-cut=" + "d".repeat(64) : "--source-cut";
 const args = ["dev","playground",row.variant,"react","prototype","--published-emitter",pin,flag];
 const scoped = Boolean((db.query("select ?='cad' and ?='digest' scoped").get(row.variant,row.cut) as any).scoped);
 if (scoped && !row.demand) { assert.throws(() => cut.preparedPlaygroundChildArgumentsV1(args,false)); continue; }
 const child = cut.preparedPlaygroundChildArgumentsV1(args,row.demand);
 assert.equal(child.includes("--published-emitter"), !scoped);
 assert.equal(child.includes(pin), !scoped);
 assert.equal(child.at(-1), flag);
 assert.equal(scoped,row.strip);
}
db.close();
console.log(JSON.stringify({rasterCases:raster.cases.length,cadCases:cad.cases.length,oracle:"SQLite"}));
