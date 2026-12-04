import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {applyPatch,parsePatch} from "diff";
import Ajv from "ajv";

const schemaPath=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json"),patch=parsePatch(readFileSync(resolve(import.meta.dir,"sourcing-rebased-admission.patch"),"utf8"))[0]!,original=readFileSync(schemaPath,"utf8"),modified=applyPatch(original,patch,{fuzzFactor:0});
if(modified===false)throw Error("Admission candidate does not match current schema");
const schema=JSON.parse(modified);
Bun.plugin({name:"rebased-sourcing-admission",setup(build){build.onLoad({filter:/🌱️birth\/🧬️schema\/🔣️\.json$/u},()=>({exports:{default:schema},loader:"object"}));}});

test("rebased admission preserves existing source cut restrictions",async()=>{
 const {rootDevPlaygroundRequestV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts"));
 const valid=new Ajv().compile(schema.$defs.PlaygroundRequest),emitter=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":");
 const cases=[
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true},accept:true},
  {request:{variant:"s",renderer:"react",profile:"prototype",sourceCut:true,sourceCutComponent:"gis"},accept:true},
  {request:{variant:"generation3d",renderer:"react",profile:"prototype",sourceCut:true,publishedEmitter:emitter},accept:true},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,sourceCutComponent:"gis"},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,publishedEmitter:emitter},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"prototype",sourceCut:true,freshLane:true},accept:false},
  {request:{variant:"sourcing",renderer:"wgpu",profile:"prototype",sourceCut:true},accept:false},
  {request:{variant:"sourcing",renderer:"react",profile:"release",sourceCut:true},accept:false},
  {request:{variant:"unknown",renderer:"react",profile:"prototype",sourceCut:true},accept:false}
 ];
 for(const {request,accept} of cases){
  const argv=["dev","playground",request.variant,request.renderer,request.profile,...("publishedEmitter" in request?["--published-emitter",emitter]:[]),...("freshLane" in request?["--fresh-lane"]:[]),"sourceCutComponent" in request?"--source-cut=gis":"--source-cut"];
  expect(valid(request)).toBe(accept);
  expect(Boolean(rootDevPlaygroundRequestV1(argv))).toBe(accept);
 }
});
