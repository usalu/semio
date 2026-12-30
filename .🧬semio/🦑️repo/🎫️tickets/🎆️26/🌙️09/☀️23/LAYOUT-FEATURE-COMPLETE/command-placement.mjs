/** 🧪️ Verifies post-link command placement against the fleet's declared queue controls. */
import assert from "node:assert/strict";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
const root = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload";
const fixture = JSON.parse(readFileSync(join(root, "🧰️command/🧪️tests/command-placement.json"), "utf8"));
const {offloadCommandV1,offloadCommandPlatformV1,offloadPinV1} = await import(pathToFileURL(resolve(root, "🟦️.ts")).href);
const wire = resolve(root,"../📡️wire");
const {GRPC_CODES_V1,GrpcErrorV1,startGrpcServerV1} = await import(pathToFileURL(join(wire,"🚪️grpc/🟦️.ts")).href);
const {decodeProtobufV1,REAPI_V1} = await import(pathToFileURL(join(wire,"📦️protobuf/🟦️.ts")).href);
const sql = new Database(":memory:");
let cases = 0;
try {
  const expected = sql.query("SELECT CASE WHEN ?1 LIKE 'pin:%' THEN 'queue' ELSE 'if-idle' END AS policy, CASE WHEN ?1 LIKE 'pin:%' THEN substr(?1,5) END AS pin");
  for (const {pin,scheduling:policy} of fixture.placements) {
    const mode = pin === null ? "distribute" : `pin:${pin}`;
    for (const tool of [fixture.tool, {...fixture.tool, name:"native-transpile"}]) {
      const {origin,peakMegabytes:peak,host} = fixture;
      const planned = offloadCommandPlatformV1(host, tool, origin, peak, offloadPinV1({SEMIO_OFFLOAD:mode}));
      const values = new Map(planned.map(row => [row.name,row.value]));
      const actual = {policy:values.get("semio-offload"),pin:values.get("semio-pin")??null};
      assert.deepEqual(actual, {policy,pin}, mode);
      assert.deepEqual(actual, expected.get(mode), tool.name);
      assert.equal(values.get("semio-origin"),origin);
      assert.equal(values.get("semio-peak-mb"),String(peak));
      cases++;
    }
  }
} finally {
  sql.close();
}
const scratch = fileURLToPath(new URL("./🗑️generated", import.meta.url));
mkdirSync(scratch, {recursive:true});
const sessionRoot = mkdtempSync(join(scratch,"placement-"));
const blobs = new Map(), submitted = [];
const server = await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:{
  "build.bazel.remote.execution.v2.Execution/Execute": async function* (request) {
    const action = decodeProtobufV1(REAPI_V1.action,blobs.get(request.action_digest.hash));
    const command = decodeProtobufV1(REAPI_V1.command,blobs.get(action.command_digest.hash));
    submitted.push([action.platform.properties,command.platform.properties]);
    throw new GrpcErrorV1(GRPC_CODES_V1.RESOURCE_EXHAUSTED,"fixture does not run remote commands");
  }
}});
try {
  const content = {
    missing:async (_instance,digests) => digests.filter(row=>!blobs.has(row.hash)),
    write:async (_instance,digest,bytes) => { blobs.set(digest.hash,bytes); },
    release:async () => {},
  };
  for (const {pin,scheduling:policy} of fixture.placements) {
    const mode = pin === null ? "distribute" : `pin:${pin}`;
    const result = await offloadCommandV1({tool:fixture.tool,arguments:[],inputs:new Map(),outputs:new Map(),root:sessionRoot,
      environment:{SEMIO_OFFLOAD:mode},label:"placement continuity",key:null,signal:AbortSignal.timeout(5000),
      ports:{content,endpoint:server.url,token:"fixture",instance:"test"}});
    assert.equal(result.kind,"local",mode);
    const [action,command] = submitted.at(-1) ?? [];
    assert.deepEqual(action,command,mode);
    const properties = new Map(action.map(row=>[row.name,row.value]));
    assert.equal(properties.get("semio-offload"),policy,mode);
    assert.equal(properties.get("semio-pin")??null,pin,mode);
  }
  assert.equal(submitted.length,fixture.placements.length);
} finally {
  await server.stop();
  rmSync(sessionRoot,{recursive:true});
}
console.log(JSON.stringify({cases,wireActions:submitted.length}));
