import {test,expect} from "bun:test";
import Ajv from "ajv";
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
 const project=await Bun.file(new URL("../../../../📦️packages/🦀️rust/📋️project.json",import.meta.url)).json();const target=project.targets["guest-retained-check"];expect(target.cache).toBe(false);expect(target.dependsOn).toBeUndefined();expect(target.metadata.semio.execution).toEqual({version:1,kind:"source"});expect(target.inputs).not.toContain("default");expect(target.inputs.some((row:unknown)=>typeof row==="string"&&row.includes("🌐️guest/"))).toBe(true);
});
