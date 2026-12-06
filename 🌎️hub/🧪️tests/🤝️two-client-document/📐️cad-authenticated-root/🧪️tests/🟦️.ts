import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {cadReloadMatchesV1} from "../🧬️reload/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

test("CAD reconnect keeps the original B account and checkpoint apart from A",()=>{
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");
 const query=db.query("SELECT ? <> ? AND ? = ? AND ? <> ? AND ? <> ? AND ? <> ? AND ? = 1 AS accepted");
 for(const row of fixture.cases){
  const oracle=query.get(row.firstClientId,row.reloadClientId,row.firstToken,row.reloadToken,row.firstToken,row.otherToken,row.firstActor,row.otherActor,row.reloadActor,row.otherActor,Number(row.checkpointMatches)) as {accepted:number};
  const actual=cadReloadMatchesV1({...row,firstCheckpoint:fixture.checkpoint,reloadCheckpoint:row.checkpointMatches?fixture.checkpoint:{...fixture.checkpoint,id:"other"}});
  expect(Boolean(oracle.accepted),row.name).toBe(row.expected);expect(actual,row.name).toBe(row.expected);
 }
 db.close();
});


test("CAD socket Session identifies the authorized actor",async()=>{
 const {cadSessionActorMatchesV1}=await import("../🧬️session/🟦️.ts");
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");const q=db.query("SELECT ? = ? AS accepted");
 for(const row of fixture.sessions){
  const oracle=q.get(row.actual,row.expectedActor) as {accepted:number};
  expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
  expect(cadSessionActorMatchesV1({Session:{actor:row.actual}},row.expectedActor),row.name).toBe(row.accepted);
 }
 expect(cadSessionActorMatchesV1({},"actor-a")).toBe(false);
 db.close();
});


test("CAD creation retry retains one ready artifact and its request stays private",async()=>{
 const {cadCreationReplayMatchesV1}=await import("../🧬️creation/🟦️.ts");
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:"),query=db.query("SELECT ? = ? AND ? = ? AND ? = 404 AS accepted");
 const original={phase:"ready",requestId:"request-a",spaceId:"space-a",catalogGenerationId:"generation-a",ready:{artifactId:"artifact-a"}};
 for(const row of fixture.creationCases){const replay={...original,requestId:row.replayId,ready:{artifactId:row.replayArtifact}},oracle=query.get(original.requestId,row.replayId,original.ready.artifactId,row.replayArtifact,row.peerStatus) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.expected);expect(cadCreationReplayMatchesV1(original,replay,row.peerStatus),row.name).toBe(row.expected);}
 db.close();
});


test("a foreign author cannot consume the creator plan receipt",async()=>{
 const {cadForeignExchangeRefusedV1}=await import("../🧬️exchange/🟦️.ts");
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:"),query=db.query("SELECT ? = 401 AND ? = 200 AS accepted");
 for(const row of fixture.exchangeCases){const oracle=query.get(row.foreign,row.owner) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.expected);expect(cadForeignExchangeRefusedV1(row.foreign,row.owner),row.name).toBe(row.expected);}
 db.close();
});


test("a reconnected author converges on the committed CAD events exactly once and in order",async()=>{
 const {cadEventsConvergedV1}=await import("../🧬️convergence/🟦️.ts");
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:"),query=db.query("SELECT (SELECT count(*) FROM json_each(?1))=(SELECT count(DISTINCT value) FROM json_each(?1)) AND (SELECT count(*) FROM json_each(?2) c JOIN json_each(?1) o ON o.value=c.value)=(SELECT count(*) FROM json_each(?2)) AND NOT EXISTS (SELECT 1 FROM json_each(?2) c1 JOIN json_each(?2) c2 ON c2.key=c1.key+1 JOIN json_each(?1) o1 ON o1.value=c1.value JOIN json_each(?1) o2 ON o2.value=c2.value WHERE o2.key<o1.key) AS accepted");
 for(const row of fixture.convergenceCases){const oracle=query.get(JSON.stringify(row.observed),JSON.stringify(row.committed)) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.expected);expect(cadEventsConvergedV1(row.committed,row.observed),row.name).toBe(row.expected);}
 db.close();
});


import {readFileSync} from "node:fs";
test("the shared CAD envelope fixture carries decodable operation bytes and a closed hash chain",()=>{
 const fixtureSchema={type:"object",additionalProperties:false,required:["schema","version","documentSchema","baseSnapshot","baseSnapshotSha256","envelopes","afterForwardSha256","finalSha256"],properties:{schema:{const:"semio.hub.cad-mutation-envelopes/v1"},version:{const:1},documentSchema:{const:"cad.cad"},baseSnapshot:{type:"object"},baseSnapshotSha256:{type:"string",pattern:"^[0-9a-f]{64}$"},afterForwardSha256:{type:"string",pattern:"^[0-9a-f]{64}$"},finalSha256:{type:"string",pattern:"^[0-9a-f]{64}$"},envelopes:{type:"array",minItems:4,items:{type:"object",additionalProperties:false,required:["mutationId","role","kind","mutation","diffSchema","diffBase64","inverseSchema","inverseBase64","snapshotSha256After"],properties:{mutationId:{type:"string"},role:{type:"string"},kind:{type:"string"},mutation:{type:"object"},diffSchema:{const:"cad.cad.operation"},diffBase64:{type:"string",pattern:"^[A-Za-z0-9+/]+={0,2}$"},inverseSchema:{const:"cad.cad.operation.inverse"},inverseBase64:{type:"string",pattern:"^[A-Za-z0-9+/]*={0,2}$"},snapshotSha256After:{type:"string",pattern:"^[0-9a-f]{64}$"}}}}}};
 const cad=JSON.parse(readFileSync(new URL("../../../🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json",import.meta.url),"utf8"));
 const validate=new Ajv({strict:true}).compile(fixtureSchema);expect(validate(cad),JSON.stringify(validate.errors)).toBe(true);
 expect(new Set(cad.envelopes.map((row:{mutationId:string})=>row.mutationId)).size).toBe(cad.envelopes.length);
 expect(cad.envelopes.every((row:{kind:string;mutation:{mutation:string}})=>row.kind===row.mutation.mutation)).toBe(true);
 expect(cad.envelopes.slice(0,2).map((row:{kind:string})=>row.kind)).toEqual(["createShapeModel","moveReference"]);
 expect(cad.envelopes.slice(0,2).every((row:{role:string})=>row.role.startsWith("forward-"))&&cad.envelopes.slice(2).every((row:{role:string})=>row.role.startsWith("inverse-"))).toBe(true);
 for(const row of cad.envelopes){expect(Buffer.from(row.diffBase64,"base64").toString("base64")).toBe(row.diffBase64);expect(Buffer.from(row.diffBase64,"base64").length).toBeGreaterThan(1);}
 expect(cad.envelopes[1].snapshotSha256After).toBe(cad.afterForwardSha256);
 expect(cad.afterForwardSha256).not.toBe(cad.baseSnapshotSha256);expect(cad.envelopes[0].snapshotSha256After).not.toBe(cad.baseSnapshotSha256);expect(cad.envelopes[2].snapshotSha256After).toBe(cad.envelopes[0].snapshotSha256After);
 expect(cad.finalSha256).toBe(cad.baseSnapshotSha256);
 expect(cad.envelopes[cad.envelopes.length-1].snapshotSha256After).toBe(cad.finalSha256);
});
