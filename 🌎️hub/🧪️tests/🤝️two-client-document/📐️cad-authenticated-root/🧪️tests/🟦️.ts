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
