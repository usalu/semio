/** 🛡️ Contract of the pinned tool paths and the single-instance lock of `repo cache gc`: the collection verifies and repairs the tools after it runs, and a second collection waits for or is refused by the running one.
 * @see ../../🛡️tool-pins/🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {selectToolRowsV1} from "../../../🧰️tool-setup/⌨️command/🟦️.ts";
import {CACHE_GC_TOOL_PINS_V1,cacheGcPinsMissingV1,verifyToolsAfterGcV1,withSingleCacheGcV1} from "../../🛡️tool-pins/🟦️.ts";

let base="";
beforeAll(()=>{base=mkdtempSync(join(tmpdir(),"cgc-pins-"));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

test("the pinned Cargo home paths read as missing in an empty image root and present once they exist",()=>{
 const image=mkdtempSync(join(base,"image-"));
 expect(cacheGcPinsMissingV1(image)).toEqual([...CACHE_GC_TOOL_PINS_V1.pins]);
 for(const pin of CACHE_GC_TOOL_PINS_V1.pins){mkdirSync(join(image,pin),{recursive:true});}
 expect(cacheGcPinsMissingV1(image)).toEqual([]);
});

const readiness=(state:{missing:string[];registry:boolean;repairs:number;repairFixes:boolean;repairThrows?:boolean},lines:string[])=>({
 missing:()=>state.missing,verifyRegistry:async()=>state.registry,
 repair:async()=>{state.repairs++;if(state.repairThrows)throw new Error("offline");if(state.repairFixes){state.missing=[];state.registry=true;}},
 write:(line:string)=>{lines.push(line);}
});

test("an intact registry and Cargo home are left alone",async()=>{
 const state={missing:[],registry:true,repairs:0,repairFixes:true},lines:string[]=[];
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(true);
 expect(state.repairs).toBe(0);expect(lines).toHaveLength(2);expect(lines[0]).toContain("bazel");expect(lines[0]).toContain(" / ");
});

test("a missing pinned path or a registry that fails verification is repaired through tools setup and verified again",async()=>{
 for(const [missing,registry] of [[["cargo/home/bin"],true],[[],false]] as const){
  const state={missing:[...missing],registry,repairs:0,repairFixes:true},lines:string[]=[];
  expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(true);
  expect(state.repairs).toBe(1);
  expect(lines.join("\n")).toContain("repairing through `repo tools setup all`");expect(lines.at(-1)).toContain("Repaired");
 }
});

test("a repair that cannot fix the tools reports why and returns not ready",async()=>{
 const lines:string[]=[],state={missing:["cargo/home/.semio-ready"],registry:true,repairs:0,repairFixes:false,repairThrows:true};
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(false);
 expect(lines.at(-1)).toContain("offline");
});

const lock=()=>{
 const held=new Set<string>(),waiting:string[]=[];
 return{held,acquire:async(resource:string,timeoutMs:number)=>{
  if(!held.has(resource)){held.add(resource);return{release:()=>{held.delete(resource);}};}
  waiting.push(resource+":"+timeoutMs);
  throw Object.assign(new Error("Resource lease timed out: "+resource),{texts:{en:"held by pid 4242 `repo cache gc`",de:"gehalten von pid 4242 `repo cache gc`"}});
 },waiting};
};

test("the second collection of a machine is refused with the holder named, and the first runs undisturbed",async()=>{
 const state=lock(),lines:string[]=[],events:string[]=[];
 const options={acquire:state.acquire,write:(line:string)=>{lines.push(line);}};
 const first=await withSingleCacheGcV1("/workspace",options,async()=>{events.push("first");return withSingleCacheGcV1("/workspace",options,async()=>{events.push("second");}).then(()=>"unexpected",error=>String((error as Error).message));});
 expect(first).toContain("pid 4242");expect(first).toContain("Another `repo cache gc` still runs");
 expect(events).toEqual(["first"]);
 expect(lines.join("\n")).toContain("waiting up to");
 expect([...state.held],"released after the run").toEqual([]);
});

test("a second collection that finds the first finished in time runs after it",async()=>{
 let busy=true;const events:string[]=[],lines:string[]=[];
 const result=await withSingleCacheGcV1("/workspace",{write:line=>{lines.push(line);},acquire:async(_resource,timeoutMs)=>{
  if(timeoutMs===0&&busy){busy=false;throw Object.assign(new Error("Resource lease timed out: x"),{texts:{en:"held",de:"gehalten"}});}
  return{release:()=>{events.push("release");}};
 }},async()=>{events.push("run");return 7;});
 expect(result).toBe(7);expect(events).toEqual(["run","release"]);expect(lines).toHaveLength(1);
});

test("an error that is not a lease timeout is never mistaken for a busy machine",async()=>{
 await expect(withSingleCacheGcV1("/workspace",{write:()=>{},acquire:async()=>{throw new Error("disk gone");}},async()=>1)).rejects.toThrow("disk gone");
});

test("the repair selection is a valid `runToolchainsSetupV1` selection that resolves to the whole tool table, never the literal name `all`",()=>{
 const selection=CACHE_GC_TOOL_PINS_V1.setupSelection;
 expect(selection).not.toContain("all");
 expect(selectToolRowsV1(selection).map(row=>row.id)).toEqual(selectToolRowsV1([]).map(row=>row.id));
 expect(selectToolRowsV1(selection).length).toBeGreaterThan(1);
});

test("the check and the repair leave out the bazel backend row, which reclaiming disk never needs, and keep every other tool",()=>{
 const excluded=CACHE_GC_TOOL_PINS_V1.setupExcluded,rows=selectToolRowsV1(CACHE_GC_TOOL_PINS_V1.setupSelection,excluded).map(row=>row.id);
 expect(excluded).toEqual(["bazel"]);
 expect(rows).not.toContain("bazel");
 expect(rows).toEqual(selectToolRowsV1([]).map(row=>row.id).filter(id=>id!=="bazel"));
 expect(rows.length).toBeGreaterThan(1);
});

test("a repair that cannot fix a tool still names the skipped kinds in both languages before reporting the failure",async()=>{
 const lines:string[]=[],state={missing:[],registry:false,repairs:0,repairFixes:false};
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(false);
 expect(lines[0]).toMatch(/left out of the check.*\/.*Werkzeugarten/su);
 expect(lines.at(-1)).toMatch(/still incomplete.*\/.*noch unvollständig/su);
});
