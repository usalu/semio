import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with { type: "json" };

test("live Sourcing admission agrees with the schema and preserves source cut restrictions",async()=>{
 const {rootDevPlaygroundRequestV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts"));
 const valid=new Ajv().compile(schema.$defs.PlaygroundRequest),digest="a".repeat(64),emitter=[digest,"b".repeat(64),"c".repeat(64)].join(":");
 const cases=[
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true},accept:true},
  {request:{variant:"s",renderer:"react",profile:"prototype",sourceCut:true,sourceCutComponent:"gis"},accept:true},
  {request:{variant:"generation3d",renderer:"react",profile:"prototype",sourceCut:true,publishedEmitter:emitter},accept:true},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,sourceCutDigest:digest,serveExisting:true},accept:true},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,serveExisting:true},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,sourceCutComponent:"gis"},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,publishedEmitter:emitter},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,freshLane:true},accept:false},
  {request:{variant:"sourcing",renderer:"wgpu",profile:"prototype",sourceCut:true},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"release",sourceCut:true},accept:false},
  {request:{variant:"unknown",renderer:"react",profile:"prototype",sourceCut:true},accept:false}
 ];
 for(const {request,accept} of cases){
  const cut="sourceCutComponent" in request?"--source-cut=gis":"sourceCutDigest" in request?`--source-cut=${digest}`:"--source-cut";
  const argv=["dev","playground",request.variant,request.renderer,request.profile,...("publishedEmitter" in request?["--published-emitter",emitter]:[]),...("freshLane" in request?["--fresh-lane"]:[]),...("serveExisting" in request?["--serve-existing"]:[]),cut];
  expect(valid(request)).toBe(accept);
  expect(rootDevPlaygroundRequestV1(argv)).toEqual(accept?request:null);
 }
});
