/** 🛡️ Contract of the pinned tool paths and the single-instance lock of `repo cache gc`: the collection verifies and repairs the tools after it runs, and a second collection waits for or is refused by the running one.
 * @see ../../🛡️tool-pins/🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {selectToolRowsV1} from "../../../🧰️tool-setup/⌨️command/🟦️.ts";
import {cacheArgumentsV1} from "../../⌨️command/🟦️.ts";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {CACHE_GC_TOOL_PINS_V1,cacheGcPinsMissingV1,cacheGcToolSelectionV1,cacheGcVerifiesToolsV1,verifySelectedToolsV1,verifyToolsAfterGcV1,withSingleCacheGcV1} from "../../🛡️tool-pins/🟦️.ts";

let base="";
beforeAll(()=>{base=mkdtempSync(join(tmpdir(),"cgc-pins-"));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

test("optional Cargo receipts remain protected but do not determine readiness",()=>{
 const image=mkdtempSync(join(base,"image-"));
 expect(CACHE_GC_TOOL_PINS_V1.pins).toContain("cargo/home/.semio-ready");
 expect(CACHE_GC_TOOL_PINS_V1.optionalPins).toEqual(["cargo/home/.semio-ready"]);
 expect(cacheGcPinsMissingV1(image)).toEqual(CACHE_GC_TOOL_PINS_V1.pins.filter(pin=>!CACHE_GC_TOOL_PINS_V1.optionalPins.includes(pin)));
 for(const pin of CACHE_GC_TOOL_PINS_V1.pins.filter(pin=>!CACHE_GC_TOOL_PINS_V1.optionalPins.includes(pin))){mkdirSync(join(image,pin),{recursive:true});}
 expect(cacheGcPinsMissingV1(image)).toEqual([]);
 mkdirSync(join(image,"cargo/home/.semio-ready"),{recursive:true});
 expect(cacheGcPinsMissingV1(image)).toEqual([]);
});

const readiness=(state:{missingBefore?:string[];missing:string[];registry:boolean;repairs:number;repairFixes:boolean;repairThrows?:boolean},lines:string[])=>({
 missingBefore:state.missingBefore??[],missing:()=>state.missing,verifyRegistry:async()=>state.registry,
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
  expect(lines.join("\n")).toContain("repairing through `repo tools setup`");expect(lines.at(-1)).toContain("Repaired");
 }
});

test("a repair that cannot fix the tools reports why and returns not ready",async()=>{
 const lines:string[]=[],state={missing:["cargo/home/bin"],registry:true,repairs:0,repairFixes:false,repairThrows:true};
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(false);
 expect(lines.at(-1)).toContain("offline");
});

test("tools that were never provisioned are reported and left alone, never provisioned by a collection",async()=>{
 const absent=["cargo/home/bin","cargo/home/.global-cache"],state={missingBefore:absent,missing:[...absent],registry:false,repairs:0,repairFixes:true},lines:string[]=[];
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(true);
 expect(state.repairs).toBe(0);expect(lines.at(-1)).toContain("never provisions");expect(lines.at(-1)).toContain("Cargo-Home");
});

test("a pin the collection removed beyond the absent ones is still repaired",async()=>{
 const state={missingBefore:["cargo/home/.global-cache"],missing:["cargo/home/.global-cache","cargo/home/bin"],registry:true,repairs:0,repairFixes:true},lines:string[]=[];
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(true);
 expect(state.repairs).toBe(1);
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

test("verification and repair receive the identical authored tool selection",async()=>{
 const calls:{kind:string;names:readonly string[];excluded:readonly string[]}[]=[];
 let ready=false;
 expect(await verifyToolsAfterGcV1({missing:()=>[],verifyRegistry:async(names,excluded)=>{calls.push({kind:"verify",names,excluded});return ready;},repair:async(names,excluded)=>{calls.push({kind:"repair",names,excluded});ready=true;},write:()=>{}})).toBe(true);
 expect(calls.map(call=>call.kind)).toEqual(["verify","repair","verify"]);
 for(const call of calls){expect(call.names).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);expect(call.excluded).toEqual(CACHE_GC_TOOL_PINS_V1.setupExcluded);}
 const ids=selectToolRowsV1(calls[0]!.names,calls[0]!.excluded).map(row=>row.id);
 expect(ids.sort()).toEqual([...CACHE_GC_TOOL_PINS_V1.setupSelection].sort());
 expect(ids).not.toContain("bazel");expect(ids).not.toContain("tectonic");
});

test("failed selected-tool verification preserves its report while success stays quiet",async()=>{
 const lines:string[]=[];
 const run=(code:number)=>async(write:(line:string)=>void)=>{write("wasm-bindgen: missing");return code;};
 expect(await verifySelectedToolsV1(run(1),line=>lines.push(line))).toBe(false);
 expect(lines).toEqual(["wasm-bindgen: missing"]);
 lines.length=0;
 expect(await verifySelectedToolsV1(run(0),line=>lines.push(line))).toBe(true);
 expect(lines).toEqual([]);
});

test("a repair that cannot fix a tool still names the skipped kinds in both languages before reporting the failure",async()=>{
 const lines:string[]=[],state={missing:[],registry:false,repairs:0,repairFixes:false};
 expect(await verifyToolsAfterGcV1(readiness(state,lines))).toBe(false);
 expect(lines[0]).toMatch(/left out of the check.*\/.*Werkzeugarten/su);
 expect(lines.at(-1)).toMatch(/still incomplete.*\/.*noch unvollständig/su);
});

test("the selected Rust and snapshot areas verify every Cargo-owned tool without unrelated hooks",()=>{
 const names=cacheGcToolSelectionV1(new Set(["unit-cache","cargo-store","source-snapshots"]));
 const all=selectToolRowsV1([]);
 const rust=all.filter(row=>row.id==="rustup"||row.id==="rust"||row.locate.some(location=>location.kind==="provisioned"&&location.family==="cargo")).map(row=>row.id);
 expect([...names].sort()).toEqual(rust.sort());
 const db=new Database(":memory:");
 try{
  db.exec("create table selected(id text primary key); create table owned(id text primary key)");
  for(const id of names)db.query("insert into selected values(?)").run(id);
  for(const id of rust)db.query("insert into owned values(?)").run(id);
  expect(db.query("select id from selected except select id from owned").all()).toEqual([]);
  expect(db.query("select id from owned except select id from selected").all()).toEqual([]);
 }finally{db.close();}
 expect(names).not.toContain("micromamba");expect(names).not.toContain("tectonic");expect(names).not.toContain("node-native-core");
 expect(cacheGcToolSelectionV1(undefined)).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
 expect(cacheGcToolSelectionV1(new Set(["unit-cache","nx-tooling"]))).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
 expect(cacheGcToolSelectionV1(new Set())).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
});

test("graph-only collection verifies Cargo pins and selects only the graph image",()=>{
 const names=cacheGcToolSelectionV1(new Set(["graph-inference"]));
 expect(names).toEqual(CACHE_GC_TOOL_PINS_V1.rustScopedTools);
 expect(names).not.toContain("micromamba");expect(names).not.toContain("tectonic");expect(names).not.toContain("node-native-core");
 expect(cacheGcToolSelectionV1(new Set(["graph-inference","nx-tooling"]))).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
 expect(cacheGcToolSelectionV1(new Set(["graph-inference","unknown"]))).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
});

test("the hard Graph bundle stays inside its graph-owned image and keeps Cargo checks",()=>{
 const ids=["graph-inference","graph-closures","graph-derived-nodes","graph-stat-index","graph-lock-closures","graph-generations"],ledger=cacheLedgerV1(),only=new Set(ids);
 for(const id of ids)expect(ledger.areas.find(area=>area.id===id)).toMatchObject({partition:"graph",managed:{owner:"graph"}});
 expect(cacheGcToolSelectionV1(only)).toEqual(CACHE_GC_TOOL_PINS_V1.rustScopedTools);
 expect(cacheGcToolSelectionV1(new Set([...ids,"nx-tooling"]))).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
 expect(cacheGcToolSelectionV1(new Set([...ids,"unknown"]))).toEqual(CACHE_GC_TOOL_PINS_V1.setupSelection);
});

test("a bounded maintenance collection of areas without pins never owes the tool verification, any other collection does",()=>{
 const only=(...args:string[])=>cacheArgumentsV1(["gc",...args]).only;
 expect(cacheGcVerifiesToolsV1(only("--reclaim=1073741824","--area=scratch,nx-tmp,rust-tmp,test-sandbox"))).toBe(false);
 expect(cacheGcVerifiesToolsV1(only("--area=unit-cache"))).toBe(false);
 expect(cacheGcVerifiesToolsV1(only())).toBe(true);
 expect(cacheGcVerifiesToolsV1(only("--area=cargo-home"))).toBe(true);
 expect(cacheGcVerifiesToolsV1(only("--area=scratch,rust"))).toBe(true);
 for(const id of CACHE_GC_TOOL_PINS_V1.verifiedAreas)expect(()=>cacheArgumentsV1(["gc","--area="+id])).not.toThrow();
});
