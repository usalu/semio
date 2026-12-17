import {test,expect} from "bun:test";
import Ajv from "ajv";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readBoundedGuestFileV1,readRetainedGuestInputV1,readRetainedGuestResultV1} from "../🟦️.ts";
const sha="a".repeat(64),base={version:1,sourceDigest:sha,sourceRoot:process.cwd(),provenance:process.cwd()+"/receipt",provenanceSha256:sha,componentSha256:sha,bridgeSha256:sha,sourcePins:[{path:"src/a",sha256:sha}]};
test("retained guest input is closed and source pins cannot escape",()=>{
 const oracle=new Ajv({strict:false}).compile(schema);const cases=[{value:base,valid:true},{value:{...base,extra:1},valid:false},{value:{...base,componentSha256:"bad"},valid:false},{value:{...base,sourcePins:[]},valid:false}];
 for(const row of cases){expect(oracle(row.value)).toBe(row.valid);if(row.valid)expect(readRetainedGuestInputV1(row.value)).toEqual(row.value);else expect(()=>readRetainedGuestInputV1(row.value)).toThrow();}
 for(const path of ["../escape","/absolute","a/../b","a\\b","C:drive"])expect(()=>readRetainedGuestInputV1({...base,sourcePins:[{path,sha256:sha}]})).toThrow();
 expect(()=>readRetainedGuestInputV1({...base,sourcePins:[...base.sourcePins,...base.sourcePins]})).toThrow();
});

test("guest evidence requires both apps and returned stock",()=>{
 const result={version:1,kind:"bim-local-guest-result",componentSha256:sha,bridgeSha256:sha,admission:{reservedMegabytes:2048,retained:true},result:{applicationIds:["s.bim.model@1/*#editor","s.bim.model@1/*#viewer"],stockReturned:true}};
 expect(readRetainedGuestResultV1(result,sha,sha)).toEqual(result);
 for(const row of [{...result,result:{applicationIds:["s.bim.model@1/*#editor"],stockReturned:true}},{...result,result:{...result.result,stockReturned:false}},{...result,componentSha256:"b".repeat(64)},{...result,admission:{reservedMegabytes:2047,retained:true}},{...result,admission:{reservedMegabytes:2048,retained:false}}])expect(()=>readRetainedGuestResultV1(row,sha,sha)).toThrow();
});

test("bounded file reads refuse excess and cancellation",async()=>{
 const path=import.meta.path,actual=await Bun.file(path).text();expect((await readBoundedGuestFileV1(path,16384)).toString()).toBe(actual);await expect(readBoundedGuestFileV1(path,1)).rejects.toThrow();const stop=new AbortController();stop.abort();await expect(readBoundedGuestFileV1(path,16384,stop.signal)).rejects.toThrow();
});

test("retained guest target names only its own router and guest inputs",async()=>{
 const project = await Bun.file(new URL("../../../../📦️packages/🦀️rust/📋️project.json", import.meta.url)).json();
 const target = project.targets["guest-retained-check"];
 expect(target.options.command).toBe("repo ./📜️script.ts guest-retained-check");
 expect(target.cache).toBe(false);
 expect(target.dependsOn).toBeUndefined();
 expect(target.metadata.semio.execution).toEqual({ version: 1, kind: "source" });
 expect(target.inputs).not.toContain("default");
 expect(target.inputs).toContainEqual({ env: "SEMIO_BIM_RETAINED_GUEST_INPUT" });
 expect(target.inputs.some((row: unknown) => typeof row === "string" && row.includes("🌐️guest/"))).toBe(true);
});

test("the direct retained guest command reaches its input contract without a graph",async()=>{
  const entry = new URL("../../../../📦️packages/🦀️rust/📜️script.ts", import.meta.url);
  const child = Bun.spawn(["repo", fileURLToPath(entry), "guest-retained-check"], {
    cwd: process.cwd(), env: {...process.env, SEMIO_BIM_RETAINED_GUEST_INPUT: "relative.json"}, stdout: "pipe", stderr: "pipe"
  });
  const [,stderr,status] = await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  expect(status).toBe(1);
  expect(stderr).toMatch(/^(?:Error|error): Set SEMIO_BIM_RETAINED_GUEST_INPUT to the absolute path/mu);
});

test("direct retained guest issues only its exact native caller",async()=>{
 const {retainedGuestCallerV1}=await import("../caller.ts");
 const {readNativeCallerAuthorityV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");
 const fixture=await Bun.file(new URL("./caller.json",import.meta.url)).json();
 const callerSchema=await Bun.file(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️caller.json",import.meta.url)).json();
 const validateCaller=new Ajv({strict:false}).compile(callerSchema);
 const oracle=new Ajv({strict:false}).compile({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["argv","tool","valid"],properties:{argv:{type:"array",items:{type:"string"}},tool:{enum:["nx","bazel"]},valid:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false});
 expect(oracle(fixture)).toBe(true);
 for(const row of fixture.cases){
  if(!row.valid){expect(()=>retainedGuestCallerV1(process.cwd(),row.argv,{SEMIO_BUILD_TOOL:row.tool})).toThrow();continue;}
  const value=retainedGuestCallerV1(process.cwd(),row.argv,{SEMIO_BUILD_TOOL:row.tool});
  expect(validateCaller(value)).toBe(true);
  const authority=readNativeCallerAuthorityV1(value);
  expect(authority.role).toBe("build-orchestration");expect(authority.repositoryRoot).toBe(process.cwd());expect(value.tool).toBe(row.tool);
  expect(value.arguments.at(-1)).toBe("guest-retained-check");expect(value.native.artifactDirectory.startsWith(process.cwd())).toBe(true);
 }
});
