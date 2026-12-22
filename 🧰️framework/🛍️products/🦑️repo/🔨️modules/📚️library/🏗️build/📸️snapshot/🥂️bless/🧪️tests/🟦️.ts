/** 🥂️ Contract: a declared bless run publishes the rewritten source files of its frozen snapshot back to the live tree, only the ones that differ, only inside the declared source roots, never over a live file that changed since the capture, and puts the lane copy back to the frozen content. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {readSnapshotPolicyV1,snapshotFingerprintV1,snapshotStatV1,validateSnapshotDocumentV1} from "../../🟦️.ts";
import {blessChangedV1,blessPublishV1,snapshotBlessSwitchV1,snapshotBlessWritebackV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type CaseV1={name:string;path:string;capture?:string|null;snapshot?:string|null;live?:string|null;expect:string};
const cases=fixture.cases as readonly CaseV1[];
const scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const world=()=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"bless-")));scratches.push(root);const live=join(root,"live"),snapshot=join(root,"snapshot");mkdirSync(live);mkdirSync(snapshot);return {root,live,snapshot};};
const put=(root:string,path:string,text:string)=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return file;};
const text=(root:string,path:string):string|null=>{try{return readFileSync(join(root,...path.split("/")),"utf8");}catch{return null;}};
const oracle=JSON.parse(spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../../🔣️.json"),join(import.meta.dir,"../../../../../../../../🔨️modules/🧪️test/🧫️fixture-update/🔣️.json")],{encoding:"utf8"}).stdout) as {decisions:string[];switches:(string|null)[]};

const run=()=>{
 const {root,live,snapshot}=world(),frozen=new Map<string,string>(),real=cases.filter(row=>row.snapshot!==undefined);
 put(root,"escape.txt","secret");
 for(const row of real){
  if(row.capture!=null)put(live,row.path,row.capture);
  if(row.capture!=null){frozen.set(row.path,snapshotFingerprintV1(snapshotStatV1(join(live,...row.path.split("/")))!));}
 }
 for(const row of real){
  if(row.live!==row.capture){if(row.live==null)rmSync(join(live,...row.path.split("/")));else put(live,row.path,row.live);}
  put(snapshot,row.path,row.snapshot!);
 }
 const result=blessPublishV1({liveRoot:live,snapshotRoot:snapshot,paths:cases.map(row=>row.path),frozen,roots:fixture.roots,maximumBytes:policy.bless.maximumBytes});
 return {root,live,snapshot,result};
};

test("the declared decision table equals an independent Python implementation",()=>{
 const outcome=run();
 const observed=cases.map(row=>outcome.result.published.has(row.path)?"publish":outcome.result.same.includes(row.path)?"same":outcome.result.conflicts.includes(row.path)?"conflict":outcome.result.refused.includes(row.path)?"refused":"missing");
 expect<unknown>(observed).toEqual(cases.map(row=>row.expect));
 expect(oracle.decisions).toEqual(observed);
});

test("a modified file reaches the live tree byte for byte, the others stay as they were, and nothing escapes",()=>{
 const {root,live,snapshot,result}=run();
 for(const row of cases.filter(row=>row.snapshot!==undefined)){
  const now=text(live,row.path);
  if(row.expect==="publish")expect(now).toBe(row.snapshot!);else expect(now).toBe(row.live??null);
 }
 expect(text(root,"escape.txt")).toBe("secret");
 expect(existsSync(join(root,"..","escape.txt"))).toBe(false);
 expect(existsSync("/etc/semio-bless-escape")).toBe(false);
 const strays=(directory:string):string[]=>readdirSync(directory,{recursive:true,encoding:"utf8"}).filter(name=>name.includes(".bless-"));
 expect(strays(live)).toEqual([]);expect(strays(snapshot)).toEqual([]);
 expect([...result.published.keys()].sort()).toEqual(cases.filter(row=>row.expect==="publish").map(row=>row.path).sort());
 const hashes=[...result.published.values()];expect(hashes.every(hash=>/^[0-9a-f]{64}$/u.test(hash))).toBe(true);
});

test("a published file is put back to the frozen content in the lane and a new file leaves the lane",()=>{
 const {snapshot}=run();
 for(const row of cases.filter(row=>row.expect==="publish"))expect(text(snapshot,row.path)).toBe(row.capture??null);
 for(const row of cases.filter(row=>row.expect==="conflict"))expect(text(snapshot,row.path)).toBe(row.snapshot!);
});

test("a symbolic link in the live path or at the live leaf is refused and its target is never written",()=>{
 if(process.platform==="win32")return;
 const {root,live,snapshot}=world();
 mkdirSync(join(root,"outside"));put(root,"outside/f.txt","secret");
 mkdirSync(join(live,"lib"),{recursive:true});symlinkSync(join(root,"outside"),join(live,"lib","out"));
 put(snapshot,"lib/out/f.txt","new");
 put(live,"lib/real.txt","old");symlinkSync(join(root,"outside","f.txt"),join(live,"lib","leaf.txt"));
 put(snapshot,"lib/leaf.txt","new");
 const result=blessPublishV1({liveRoot:live,snapshotRoot:snapshot,paths:["lib/out/f.txt","lib/leaf.txt"],frozen:new Map(),roots:["lib"],maximumBytes:1000});
 expect(result.refused).toEqual(["lib/leaf.txt","lib/out/f.txt"]);expect(result.published.size).toBe(0);
 expect(text(root,"outside/f.txt")).toBe("secret");expect(lstatSync(join(live,"lib","leaf.txt")).isSymbolicLink()).toBe(true);
});

test("a file above the byte bound is refused and the live file stays",()=>{
 const {live,snapshot}=world();put(live,"lib/big.bin","old");put(snapshot,"lib/big.bin","0123456789");
 const frozen=new Map([["lib/big.bin",snapshotFingerprintV1(snapshotStatV1(join(live,"lib","big.bin"))!)]]);
 const result=blessPublishV1({liveRoot:live,snapshotRoot:snapshot,paths:["lib/big.bin"],frozen,roots:["lib"],maximumBytes:4});
 expect(result.refused).toEqual(["lib/big.bin"]);expect(text(live,"lib/big.bin")).toBe("old");
});

test("the switch table equals an independent Python implementation",()=>{
 const observed=fixture.switches.map(row=>snapshotBlessSwitchV1(row.environment)??null);
 expect(observed).toEqual(fixture.switches.map(row=>row.expect));
 expect(oracle.switches).toEqual(observed);
});

test("the write-back finds only the files written since the start, skips links and lock files, and publishes them with the lane put back",()=>{
 const {live,snapshot}=world(),limits=readSnapshotPolicyV1({...policy,roots:["lib"],rustRoots:[]});
 const old=new Date(Date.now()-3_600_000);
 for(const [path,body] of [["lib/old.txt","same"],["lib/golden.txt","before"],["lib/Cargo.lock","lock"]] as const){put(live,path,body);put(snapshot,path,body);}
 for(const path of ["lib/old.txt","lib/golden.txt","lib/Cargo.lock"]){const file=join(snapshot,...path.split("/"));utimesSync(file,old,old);}
 const frozen=new Map(["lib/old.txt","lib/golden.txt","lib/Cargo.lock"].map(path=>[path,snapshotFingerprintV1(snapshotStatV1(join(live,...path.split("/")))!)] as const));
 put(snapshot,"lib/golden.txt","after");put(snapshot,"lib/Cargo.lock","rewritten");put(snapshot,"lib/created.txt","new");
 const sinceMs=Date.now()-60_000;
 expect(blessChangedV1({snapshotRoot:snapshot,heavyMembers:[],sinceMs},limits)).toEqual(["lib/created.txt","lib/golden.txt"]);
 const result=snapshotBlessWritebackV1({liveRoot:live,snapshotRoot:snapshot,heavyMembers:[],sinceMs,frozen,roots:["lib"]},limits);
 expect([...result.published.keys()]).toEqual(["lib/created.txt","lib/golden.txt"]);
 expect(text(live,"lib/golden.txt")).toBe("after");expect(text(live,"lib/created.txt")).toBe("new");expect(text(live,"lib/Cargo.lock")).toBe("lock");
 expect(text(snapshot,"lib/golden.txt")).toBe("before");expect(text(snapshot,"lib/created.txt")).toBeNull();
 const again=snapshotBlessWritebackV1({liveRoot:live,snapshotRoot:snapshot,heavyMembers:[],sinceMs,frozen,roots:["lib"]},limits);
 expect(again.published.size).toBe(0);
});

test("more rewritten files than the policy bound fail without publishing anything",()=>{
 const {live,snapshot}=world(),limits=readSnapshotPolicyV1({...policy,roots:["lib"],rustRoots:[],bless:{...policy.bless,maximumFiles:1}});
 put(snapshot,"lib/a.txt","a");put(snapshot,"lib/b.txt","b");
 expect(()=>snapshotBlessWritebackV1({liveRoot:live,snapshotRoot:snapshot,heavyMembers:[],sinceMs:Date.now()-60_000,frozen:new Map(),roots:["lib"]},limits)).toThrow();
 expect(existsSync(join(live,"lib"))).toBe(false);
});

test("the policy declares the bless run under the closed schema and refuses unknown keys",()=>{
 expect(Object.keys(readSnapshotPolicyV1(policy).bless).sort()).toEqual(["examples","maximumBytes","maximumFiles","slackMilliseconds"]);
 expect(()=>readSnapshotPolicyV1({...policy,bless:{...policy.bless,extra:1}})).toThrow();
 expect(()=>readSnapshotPolicyV1({...policy,bless:{...policy.bless,environment:["SEMIO_UPDATE_GOLDEN"]}})).toThrow();
 expect(schema.definitions.Policy.required).toContain("bless");
 expect(validateSnapshotDocumentV1).toBeFunction();
});
