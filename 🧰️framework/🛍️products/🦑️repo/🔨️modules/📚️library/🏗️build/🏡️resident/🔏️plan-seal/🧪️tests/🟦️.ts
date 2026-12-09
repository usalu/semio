/** 🔏️ Contract: a plan request of the same shape is answered from the sealed plan after one pass of cheap probes while nothing it observed moved; any change it observed, a lost input revision or another implementation reads the plan again.
 * @see ../🟨️.mjs */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {observedFs} from "../../../👁️observation/🟨️.mjs";
import {createRevisionCaptureHookV1} from "../../../🧊️revision/🔌️plan/🟦️.ts";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {PLAN_SEAL_POLICY_V1,canonicalPlanArgumentsV1,createPlanSealStoreV1,planSealKeyV1,planSealLineV1,sealedPlanEntryV1} from "../🟨️.mjs";
import vectors from "./🔣️.json" with {type:"json"};

const directories:string[]=[];
const scratch=(name:string):string=>{const path=mkdtempSync(join(tmpdir(),`seal-${name}-`));directories.push(path);return path;};
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});

test("canonical arguments and seal keys equal the table the independent Python oracle computes",()=>{
 for(const row of vectors.arguments)expect(canonicalPlanArgumentsV1(row.input),row.name).toEqual(row.expect);
 for(const row of vectors.keys)expect(planSealKeyV1(row.fields as never),row.name).toBe(row.expect);
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),"check",join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});

test("every field that decides what a plan contains changes the key, the ones that only decide who asks do not exist in it",()=>{
 const base={implementation:"i",root:"/w",targets:["a:b"],arguments:["run","a:b"],tool:"nx",graphPolicy:"current" as const};
 const key=planSealKeyV1(base);
 for(const changed of [{implementation:"j"},{root:"/v"},{targets:["a:c"]},{arguments:["run","a:c"]},{tool:"bazel"},{graphPolicy:"fresh" as const},{snapshot:"s"}])expect(planSealKeyV1({...base,...changed})).not.toBe(key);
 expect(planSealKeyV1({...base,arguments:["run","a:b","--parallel","8","--output=static","--skip-cache"]})).toBe(key);
});

const entryOf=(key:string,revision="a".repeat(64))=>({version:1 as const,key,revision,rows:[{id:"a:b",dependsOn:[],cacheable:true,outputs:[],root:"a",target:"b",declaration:"x"}],slice:{graph:{}},footprint:[["exists","x","","1"]] as never,sealedAtMs:1});

test("the store round-trips an entry, drops what is corrupt or foreign, refuses an oversized entry and prunes to its count",async()=>{
 const directory=scratch("store"),clock={at:1_000_000_000_000},store=createPlanSealStoreV1({directory,now:()=>clock.at,policy:{...PLAN_SEAL_POLICY_V1,maximumEntries:2,retainMilliseconds:0,maximumEntryBytes:4096}});
 const keys=["1","2","3"].map(name=>name.repeat(64));
 expect(await store.read(keys[0]!)).toBeUndefined();
 for(const key of keys){expect((await store.write(key,entryOf(key))).written).toBe(true);const file=join(directory,key+".json");clock.at+=1000;utimesSync(file,new Date(clock.at),new Date(clock.at));clock.at+=1000;}
 expect(readdirSync(directory).filter(name=>name.endsWith(".json")).length,"the oldest entry went").toBe(2);
 expect(await store.read(keys[0]!)).toBeUndefined();expect((await store.read(keys[2]!))?.key).toBe(keys[2]);
 writeFileSync(join(directory,keys[1]+".json"),"{not json");expect(await store.read(keys[1]!)).toBeUndefined();expect(existsSync(join(directory,keys[1]+".json"))).toBe(false);
 writeFileSync(join(directory,keys[2]+".json"),JSON.stringify(entryOf(keys[0]!)));expect(await store.read(keys[2]!),"an entry of another key is foreign").toBeUndefined();
 const big={...entryOf(keys[0]!),rows:Array.from({length:200},(_,at)=>({id:"p"+at+":t",dependsOn:[],cacheable:true,outputs:[],root:"r",target:"t",declaration:"y".repeat(40)}))};
 expect(await store.write(keys[0]!,big)).toMatchObject({written:false,reason:"size"});
 expect(sealedPlanEntryV1({...entryOf(keys[0]!),footprint:[["exists","x"]]},keys[0]!)).toBe(false);
});

test("the log line reads in English and German",()=>{
 const line=planSealLineV1("reused",{tasks:3,rows:9,milliseconds:4});
 expect(line).toContain("3 tasks");expect(line).toContain("3 Aufgaben");expect(line).toContain(" / ");
});

const workspace=(graph:unknown)=>{const root=scratch("ws");mkdirSync(join(root,"p"),{recursive:true});writeFileSync(join(root,"graph.json"),JSON.stringify(graph));writeFileSync(join(root,"p","package.json"),"{}");return root;};
const graphOf=(extra:string[]=[])=>({projects:{a:{name:"a",root:"a",targets:{build:{execution:"x",dependsOn:["^build"]}}},b:{name:"b",root:"b",targets:{build:{execution:"y",dependsOn:extra}}}},dependencies:[{source:"a",target:"b"}]});

const harness=(root:string,options:{implementation?:string;store?:ReturnType<typeof createPlanSealStoreV1>;cas?:ReturnType<typeof createCasStoreV1>}={})=>{
 const cas=options.cas??createCasStoreV1({root:scratch("cas")}),store=options.store??createPlanSealStoreV1({directory:scratch("seals")}),calls={slice:0,repin:0};
 const hook=createRevisionCaptureHookV1({cas}),repin=hook.repin,capture=Object.assign(async(...rest:Parameters<typeof hook>)=>hook(...rest),{repin:async(request:Parameters<typeof repin>[0])=>{calls.repin++;return repin(request);}});
 const port=createGraphPlannerPortV1({loadSlice:async()=>{calls.slice++;observedFs.existsSync(join(root,"p","later.txt"));observedFs.readdirSync(join(root,"p"));return{graph:JSON.parse(String(observedFs.readFileSync(join(root,"graph.json"),"utf8"))),generationPin:"g"};},capture:capture as never,seal:{store,implementation:options.implementation??"impl-1"}});
 const ask=(args:string[],agent="agent-a"):Promise<any>=>port.plan({index:{value:{tasks:new Map()},key:"k"},targets:["a:build"],revision:undefined,agent,priority:1,workspace:"w-"+agent,root,arguments:args,tool:"nx",graphPolicy:"current"} as never);
 return{calls,store,cas,ask};
};

test("the second request of the same shape from another agent and with other presentation options reads no slice, reports its pin and the same tasks",async()=>{
 const root=workspace(graphOf()),{calls,ask}=harness(root);
 const first=await ask(["run","a:build","--parallel","2"]);
 expect(calls.slice).toBe(1);expect((first.stats as any).seal.key).toBe("written");
 const second=await ask(["run","a:build","--verbose"],"agent-b");
 expect(calls.slice,"no slice read").toBe(1);expect(calls.repin).toBe(1);
 expect((second.stats as any).seal.key).toBe("reused");expect((second.stats as any).seal.line).toContain(" / ");
 expect(second.tasks).toEqual(first.tasks);expect(second.revision).toBe(first.revision);expect(second.slice).toEqual(first.slice);
 expect(second.pin?.holder).not.toBe(first.pin?.holder);
});

test("an edit of an observed file, a new file in an observed listing or a changed implementation reads the plan again; an unrelated edit does not",async()=>{
 const root=workspace(graphOf()),shared=harness(root);
 await shared.ask(["run","a:build"]);
 writeFileSync(join(root,"unrelated.txt"),"u");mkdirSync(join(root,"other"),{recursive:true});writeFileSync(join(root,"other","package.json"),"{\"unobserved\":1}");
 await shared.ask(["run","a:build"]);expect(shared.calls.slice,"files outside every observation never invalidate the plan").toBe(1);
 writeFileSync(join(root,"p","added.ts"),"a");
 const afterList=await shared.ask(["run","a:build"]);expect(shared.calls.slice).toBe(2);expect((afterList.stats as any).seal.key).toBe("written");
 const stable=await shared.ask(["run","a:build"]);expect(shared.calls.slice).toBe(2);expect((stable.stats as any).seal.key).toBe("reused");
 writeFileSync(join(root,"graph.json"),JSON.stringify(graphOf(["build"])));utimesSync(join(root,"graph.json"),new Date(Date.now()+60_000),new Date(Date.now()+60_000));
 const edited=await shared.ask(["run","a:build"]);expect(shared.calls.slice).toBe(3);expect(edited.tasks.find((task:any)=>task.id==="b:build")).toBeDefined();
 const other=harness(root,{store:shared.store,cas:shared.cas,implementation:"impl-2"});
 await other.ask(["run","a:build"]);expect(other.calls.slice,"another implementation never reads the seal of this one").toBe(1);
});

test("a plan whose input revision left the store is read again and sealed anew",async()=>{
 const root=workspace(graphOf()),cas=createCasStoreV1({root:scratch("cas-lost")}),{calls,ask,store}=harness(root,{cas});
 const first=await ask(["run","a:build"]);
 expect((await store.read(planSealKeyV1({implementation:"impl-1",root,tool:"nx",graphPolicy:"current",targets:["a:build"],arguments:["run","a:build"]})))?.revision).toBe(first.revision);
 rmSync(cas.objectPath(first.revision),{force:true});
 const again=await ask(["run","a:build"]);
 expect(calls.slice).toBe(2);expect((again.stats as any).seal.key).toBe("written");expect(again.tasks).toEqual(first.tasks);
});
