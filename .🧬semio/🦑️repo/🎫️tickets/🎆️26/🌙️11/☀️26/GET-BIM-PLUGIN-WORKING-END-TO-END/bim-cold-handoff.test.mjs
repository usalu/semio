import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {coldReadyV1,requireColdLeaseV1,verifyColdHandoffSourceV1,CUT} from "./bim-cold-handoff.mjs";

test("cold handoff requires the exact ready and serving identity",async()=>{
 const base=new URL("./",import.meta.url),rows=JSON.parse(await readFile(new URL("bim-cold-handoff.vectors.json",base),"utf8")),schema=JSON.parse(await readFile(new URL("bim-cold-handoff.schema.json",base),"utf8"));expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const row of rows.filter(row=>!row.mode.startsWith("source-"))){const ready={version:1,kind:"retained-browser-cold-ready",pid:123,port:12345,owner:"s:"+"a".repeat(64),sourceDigest:CUT},lease={version:1,pid:123,port:12345,owner:ready.owner,variant:"bim",profile:"prototype",state:"serving",origin:"http://127.0.0.1:12345"};if(row.mode==="owner")lease.owner="s:"+"b".repeat(64);if(row.mode==="pid")lease.pid++;if(row.mode==="port")lease.port++;if(row.mode==="state")lease.state="starting";if(row.mode==="origin")lease.origin="http://localhost:12345";if(row.mode==="cut")ready.sourceDigest="b".repeat(64);if(row.mode==="extra")ready.unexpected=true;let result=true;try{requireColdLeaseV1(coldReadyV1("[script] "+JSON.stringify(ready)),lease);}catch{result=false;}const oracle=Boolean(db.query("select ?1 = 'match'").values(row.mode)[0][0]);expect(result,row.name).toBe(oracle);expect(row.accepted,row.name).toBe(oracle);}expect(coldReadyV1("not a publisher record")).toBeUndefined();expect(coldReadyV1(JSON.stringify({version:1,kind:"retained-browser-cold-ready",pid:123,port:12345,owner:"s:"+"a".repeat(64),sourceDigest:CUT}))?.port).toBe(12345);}finally{db.close();}
});

test("cold handoff verifies compiler source while holding the exact cut", async () => {
 const base = new URL("./", import.meta.url);
 const rows = JSON.parse(await readFile(new URL("bim-cold-handoff.vectors.json", base), "utf8"));
 const source = await mkdtemp(fileURLToPath(new URL("🗑️generated/handoff-source-", base)));
 const workspace = fileURLToPath(base).replace(/[/\\]$/u, "");
 const sha = createHash("sha256").update("pinned\n").digest("hex");
 const first = "export.rs";
 const output = "/target/wasm32-wasip2/semio_hub_bim_component.wasm";
 const wasmSha = "a".repeat(64);
 const receipt = {
  schema: "semio.cargo.provenance-receipt/v1", cwd: source, status: 0, cancelled: false, strings: [],
  inputs: [[join(source, first), "file", sha]],
  units: [{
   inputs: [0],
   message: {reason: "compiler-artifact", target: {name: "semio_hub_bim_component"}, filenames: [output]},
   artifacts: [{path: output, sha256: wasmSha}],
  }],
 };
 const database = new Database(":memory:");
 try {
  await writeFile(join(source, first), "pinned\n");
  for (const row of rows.filter(row => row.mode.startsWith("source-"))) {
   let released = false;
   const hold = async (target, path, signal, body) => {
    expect(target).toBe(workspace);
    expect(path).toBe(source);
    expect(signal.aborted).toBe(false);
    if (row.mode === "source-denied") throw new Error("Source custody refused");
    try {
     return await body({
      root: row.mode === "source-wrong-root" ? join(source, "wrong") : source,
      origin: row.mode === "source-wrong-origin" ? join(workspace, "wrong") : workspace,
      digest: row.mode === "source-wrong-cut" ? "b".repeat(64) : CUT,
     });
    } finally { released = true; }
   };
   const pins = new Map([[first, row.mode === "source-pin" ? "c".repeat(64) : sha]]);
   const result = await verifyColdHandoffSourceV1({
    workspace, source, digest: CUT, receipt, wasmSha, pins,
   }, AbortSignal.timeout(1000), hold).then(() => true, () => false);
   const oracle = Boolean(database.query("select ?1 = 'source-held'").values(row.mode)[0][0]);
   expect(row.accepted, row.name).toBe(oracle);
   expect(result, row.name).toBe(oracle);
   expect(released, row.name).toBe(row.mode !== "source-denied");
  }
 } finally {
  database.close();
  await rm(source, {recursive: true, force: true});
 }
});
