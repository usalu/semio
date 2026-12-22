import {afterEach,expect,test} from "bun:test";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {diskSweepCompareV1,diskSweepListV1,diskSweepPolicyV1,diskSweepReadV1,diskSweepRoundV1,diskSweepSchemaV1,diskSweepSelectV1,diskSweepVerdictV1,diskSweepWindowV1} from "../🟨️.mjs";
import {authorityDirectoryV1,takeAuthorityRequestsV1} from "../../../../🏛️authority/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const NAME="🧰️framework/🔨️x/Cargo.toml",STALE="stale\n",FRESH="fresh\n";

const setup=(roundPaths=2500)=>{
 const root=mkdtempSync(join(tmpdir(),"semio-disk-sweep-"));scratch.push(root);
 const worktree=join(root,"tree"),storeRoot=join(root,"store");mkdirSync(worktree,{recursive:true});
 const file=(path:string,text:string)=>{mkdirSync(join(worktree,path,".."),{recursive:true});writeFileSync(join(worktree,path),text);};
 let clock=Date.now()-100_000;
 const put=(origin:string,path:string,text:string,extra:object={})=>{
  const dir=join(storeRoot,"v1","origins",origin,"segments");mkdirSync(dir,{recursive:true});
  const hlc=`${clock++}-000000-${origin}`;appendFileSync(join(dir,"000000000001.jsonl"),`${JSON.stringify({version:1,hlc,operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,kind:"file",...extra})}\n`);return hlc;
 };
 const audited:any[]=[],roster=[{originId:"g1-server"},{originId:"g1-m11"},{originId:"g1-m13"}];
 const old=Date.now()-3_600_000;
 const files=(contents:Record<string,Record<string,string>>,age=old)=>(origin:string,paths:string[])=>{const rows=contents[origin];return rows===undefined?null:new Map(paths.filter(path=>rows[path]!==undefined).map(path=>[path,{sha256:sha(rows[path]!),mtimeMs:age}]));};
 const input=(extra:object={})=>({worktree,storeRoot,self:"g1-server",roster,audit:(row:any)=>audited.push(row),ignored:()=>new Set<string>(),list:()=>[NAME],policy:{...diskSweepPolicyV1,roundPaths},...extra});
 return {worktree,storeRoot,file,put,audited,input,files};
};
const taken=(worktree:string)=>existsSync(authorityDirectoryV1(worktree))?takeAuthorityRequestsV1(worktree,Date.now()+60_000):[];
const stale=(t:ReturnType<typeof setup>)=>{t.file(NAME,FRESH);t.put("g1-m14",NAME,STALE);t.put("g1-m14",NAME,FRESH,{base:sha(STALE)});};

test("the fixture is valid against the schema and the verdict, the window and the selection give every expectation of the oracle",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},diskSweepSchemaV1).validate(fixture)).toEqual([]);
 for(const row of fixture.cases){const {expected,...rest}=row;expect(diskSweepVerdictV1(rest),JSON.stringify(row)).toBe(expected);}
 expect(new Set(fixture.cases.map((row:any)=>row.expected))).toEqual(new Set(diskSweepSchemaV1.definitions.Verdict.enum));
 for(const row of fixture.windowCases)expect(diskSweepWindowV1(row.paths,row.cursor,row.count),JSON.stringify(row)).toEqual({window:row.window,next:row.next});
 for(const row of fixture.selectCases)expect(diskSweepSelectV1(row.listed),JSON.stringify(row)).toEqual(row.selected);
});

test("the rolling window visits every path once and starts again after the end",()=>{
 const paths=Array.from({length:25},(_,index)=>`m/${String(index).padStart(2,"0")}/Cargo.toml`),seen:string[]=[];
 let cursor:string|null=null,rounds=0;
 do{const {window,next}=diskSweepWindowV1(paths,cursor,10);seen.push(...window);cursor=next;rounds++;}while(cursor!==null);
 expect(seen).toEqual(paths);expect(rounds).toBe(3);
 expect(diskSweepCompareV1("a/\u{1f9f0}","a/～")).toBeGreaterThan(0);
});

test("git lists the manifests like a directory walk does (third-party check)",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-disk-list-"));scratch.push(root);
 const names=["a/Cargo.toml","a/b/package.json","c/📋️project.json","c/Cargo.lock","c/README.md","c/node_modules/x/package.json","d/target/Cargo.toml","d/untracked/Cargo.toml","d/.hidden/ignored/Cargo.toml"];
 for(const name of names){mkdirSync(join(root,name,".."),{recursive:true});writeFileSync(join(root,name),name);}
 writeFileSync(join(root,".gitignore"),".hidden/\n");
 for(const args of [["init","-q"],["add","a","c/Cargo.lock","c/README.md","c/📋️project.json"]]){const run=spawnSync("git",["-C",root,...args]);expect(run.status).toBe(0);}
 const walked=(directory:string,prefix=""):string[]=>readdirSync(join(directory),{withFileTypes:true}).flatMap(entry=>entry.name===".git"?[]:entry.isDirectory()?walked(join(directory,entry.name),`${prefix}${entry.name}/`):[`${prefix}${entry.name}`]);
 const expected=walked(root).filter(path=>!path.startsWith(".hidden/")&&!path.includes("/.hidden/")&&["Cargo.toml","Cargo.lock","package.json","📋️project.json"].includes(path.slice(path.lastIndexOf("/")+1))&&!path.includes("node_modules/")&&!path.includes("target/")).sort(diskSweepCompareV1);
 expect(diskSweepListV1(root)).toEqual(expected);
 expect(expected).toEqual(["a/Cargo.toml","a/b/package.json","c/Cargo.lock","c/📋️project.json","d/untracked/Cargo.toml"]);
});

test("a read that leaves paths in `rest` asks again and a refusal gives null",async ()=>{
 const asked:string[][]=[];
 const call=async (request:any)=>{const chunks:string[]=[];await request.stdin({end:(text:string)=>chunks.push(text)});const {paths}=JSON.parse(chunks[0]!);asked.push(paths);const rows=paths.slice(0,2).map((path:string)=>({path,sha256:sha(path),mtimeMs:1}));return {status:0,answer:{result:{version:1,rows,rest:paths.slice(2)}}};};
 const got=await diskSweepReadV1({call,directory:"d"},{originId:"g1-m11"},["a","b","c","d","e"]);
 expect(got&&[...got.keys()]).toEqual(["a","b","c","d","e"]);expect(asked.length).toBe(3);
 expect(await diskSweepReadV1({call:async ()=>({status:1}),directory:"d"},{originId:"g1-m11"},["a"])).toBeNull();
});

test("a worker that holds an older content than the journal head is answered with one authority republish on its stale content",async ()=>{
 const t=setup();stale(t);
 const result:any=await diskSweepRoundV1(t.input({read:t.files({"g1-m11":{[NAME]:STALE},"g1-m13":{[NAME]:FRESH}})}));
 expect(result.idle).toBe(false);expect(result.workers).toBe(2);expect(result.differing).toBe(1);expect(result.requested).toBe(1);
 const rows=taken(t.worktree);
 expect(rows.length).toBe(1);expect(rows[0]).toMatchObject({path:NAME,sha256:sha(FRESH),base:sha(STALE),origin:"g1-m11"});
 expect(t.audited.map(row=>row.outcome)).toEqual(["requested"]);expect(t.audited[0].action).toBe("sweep-worker-disk");
 expect(readFileSync(join(t.worktree,NAME),"utf8")).toBe(FRESH);
});

test("two workers with different stale contents give one request, and the same path is not answered again inside its cool-down",async ()=>{
 const t=setup();stale(t);
 const read=t.files({"g1-m11":{[NAME]:STALE},"g1-m13":{[NAME]:"other\n"}});
 const first:any=await diskSweepRoundV1(t.input({read}));
 expect(first.differing).toBe(2);expect(first.requested).toBe(1);expect(taken(t.worktree).length).toBe(1);
 const second:any=await diskSweepRoundV1(t.input({read}));
 expect(second.requested).toBe(0);expect(second.reasons.cooling).toBe(2);expect(taken(t.worktree)).toEqual([]);
});

test("nothing is answered when the worker is equal, edited a moment ago, absent, or when the coordinator's file is not the journal head",async ()=>{
 const t=setup();stale(t);
 const equal:any=await diskSweepRoundV1(t.input({read:t.files({"g1-m11":{[NAME]:FRESH},"g1-m13":{}})}));
 expect([equal.differing,equal.requested]).toEqual([0,0]);
 const young:any=await diskSweepRoundV1(t.input({read:t.files({"g1-m11":{[NAME]:STALE}},Date.now()-1000)}));
 expect([young.requested,young.reasons.recent]).toEqual([0,1]);
 t.put("g1-m05",NAME,"newer than the file\n",{base:sha(FRESH)});
 const unregistered:any=await diskSweepRoundV1(t.input({read:t.files({"g1-m11":{[NAME]:STALE}})}));
 expect([unregistered.requested,unregistered.reasons.unregistered]).toEqual([0,1]);
 expect(taken(t.worktree)).toEqual([]);
});

test("a worker file whose bytes the journal never held is an unpublished edit and is never overwritten, however often the sweep comes",async ()=>{
 const t=setup();t.file(NAME,FRESH);t.put("g1-m14",NAME,FRESH);
 const read=t.files({"g1-m11":{[NAME]:"edited, not published yet\n"},"g1-m13":{[NAME]:FRESH}});
 for(let round=0;round<4;round++){
  const result:any=await diskSweepRoundV1(t.input({read}));
  expect([result.differing,result.requested,result.reasons.unproven]).toEqual([1,0,1]);
 }
 expect(taken(t.worktree)).toEqual([]);expect(t.audited).toEqual([]);
 t.put("g1-m14",NAME,"edited, not published yet\n");t.put("g1-m14",NAME,FRESH,{base:sha("edited, not published yet\n")});
 const replaced:any=await diskSweepRoundV1(t.input({read}));
 expect([replaced.requested,taken(t.worktree).length]).toEqual([1,1]);
});

test("a dry run plans and changes nothing, and an ignored, excluded or oversized coordinator file is never answered",async ()=>{
 const t=setup();stale(t);
 const dry:any=await diskSweepRoundV1(t.input({dryRun:true,read:t.files({"g1-m11":{[NAME]:STALE}})}));
 expect(dry.requested).toBe(1);expect(t.audited).toEqual([]);expect(existsSync(authorityDirectoryV1(t.worktree))).toBe(false);expect(existsSync(join(t.worktree,diskSweepPolicyV1.stateFile))).toBe(false);
 const ignored:any=await diskSweepRoundV1(t.input({ignored:()=>new Set([NAME]),read:t.files({"g1-m11":{[NAME]:STALE}})}));
 expect([ignored.requested,ignored.reasons.ignored]).toEqual([0,1]);
 const big=setup();big.file(NAME,"x".repeat(diskSweepPolicyV1.maximumFileBytes+1));big.put("g1-m14",NAME,"x");
 const oversized:any=await diskSweepRoundV1(big.input({read:big.files({"g1-m11":{[NAME]:STALE}})}));
 expect([oversized.requested,oversized.reasons["no-coordinator"]]).toEqual([0,1]);
 expect(await diskSweepRoundV1({...t.input(),self:"g1-m11"})).toEqual({idle:true});
});

test("a worker that does not answer is counted, a round reads only its window and the cursor rolls",async ()=>{
 const t=setup(2);
 const list=["a/Cargo.toml","b/Cargo.toml","c/Cargo.toml","d/Cargo.toml","e/Cargo.toml"];
 for(const path of list)t.file(path,FRESH);
 const seen:string[][]=[];
 const read=(origin:string,paths:string[])=>{if(origin==="g1-m13")return null;seen.push(paths);return new Map<string,{sha256:string;mtimeMs:number}>();};
 const rounds:any[]=[];
 for(let turn=0;turn<4;turn++)rounds.push(await diskSweepRoundV1(t.input({list:()=>list,read})));
 expect(seen).toEqual([["a/Cargo.toml","b/Cargo.toml"],["c/Cargo.toml","d/Cargo.toml"],["e/Cargo.toml"],["a/Cargo.toml","b/Cargo.toml"]]);
 expect(rounds.map(row=>row.failed)).toEqual([1,1,1,1]);
});

test("the workers are read concurrently, their order rotates every round and a round cut by its deadline still advances when a worker answered",async ()=>{
 const t=setup(1000);t.file(NAME,FRESH);
 const order:string[]=[];let active=0,peak=0;
 const read=async (origin:string,_paths:string[])=>{order.push(origin);peak=Math.max(peak,++active);await new Promise(resolve=>setTimeout(resolve,5));active--;return new Map<string,{sha256:string;mtimeMs:number}>();};
 const roster=[{originId:"g1-server"},{originId:"g1-m11"},{originId:"g1-m13"},{originId:"g1-m14"}];
 await diskSweepRoundV1(t.input({roster,read}));await diskSweepRoundV1(t.input({roster,read}));
 expect(order).toEqual(["g1-m11","g1-m13","g1-m14","g1-m13","g1-m14","g1-m11"]);expect(peak).toBe(3);
 const slow=setup(1);for(const path of ["a/Cargo.toml","b/Cargo.toml"])slow.file(path,FRESH);
 const cutRead=async (origin:string)=>{if(origin==="g1-m13")await new Promise(resolve=>setTimeout(resolve,40));return new Map<string,{sha256:string;mtimeMs:number}>();};
 const policy={...diskSweepPolicyV1,roundPaths:1,concurrency:1,deadlineMilliseconds:20};
 await diskSweepRoundV1(slow.input({list:()=>["a/Cargo.toml","b/Cargo.toml"],policy,read:cutRead}));
 expect(JSON.parse(readFileSync(join(slow.worktree,diskSweepPolicyV1.stateFile),"utf8")).cursor).toBe("a/Cargo.toml");
 const none=setup(1);none.file("a/Cargo.toml",FRESH);
 await diskSweepRoundV1(none.input({list:()=>["a/Cargo.toml","b/Cargo.toml"],policy:{...policy,deadlineMilliseconds:-1},read:cutRead}));
 expect(JSON.parse(readFileSync(join(none.worktree,diskSweepPolicyV1.stateFile),"utf8")).cursor).toBeNull();
});
