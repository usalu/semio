import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./wgpu-store-snapshot-cases.json";
const validate=new Ajv().compile({type:"object",required:["name","captured","durable","observed","accept"],properties:{name:{type:"string"},captured:{type:"integer"},durable:{type:"integer"},observed:{type:"array",minItems:1,items:{type:"integer"}},accept:{type:"boolean"}}});
const db=new Database(":memory:");
try {
  db.exec("create table observed(revision integer not null)");
  const insert=db.query("insert into observed values (?)");
  const check=db.query<{allowed:number},[number]>("select count(*) >= 2 and max(revision) = ? as allowed from observed");
  for(const row of cases) {
    assert(validate(row),row.name); db.exec("delete from observed");
    for(const revision of row.observed) insert.run(revision);
    assert.equal(Boolean(check.get(row.captured)?.allowed),row.accept,row.name);
  }
} finally { db.close(); }
const root=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/",import.meta.url);
const store=await Bun.file(new URL("🔌️plugin/🏪️store/📥️installation/🟦️.ts",root)).text();
const worker=await Bun.file(new URL("📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts",root)).text();
assert(store.includes('withStoreLease("shared", async () => readRoster(installRoot), signal)'));
assert(store.includes('withStoreLease("exclusive", () => options.mutate'));
assert(worker.includes('if (revision < extensionStoreRevision) return false'));
assert(worker.includes('extensionStoreRevision !== capturedStoreRevision'));
assert(worker.includes('extensionStoreObservation === stagedStoreObservation'));
console.log("verified snapshot ordering cases against SQLite and Store/Worker source");
