/** 🏗️ Contract: the `build-outputs` class of `repo fleet collect` plays the language-agnostic vectors of the build-output collector with the real replica boundary matcher, reports bytes per item and what it kept with the reason, lists a dry run without removing, refuses without git's answer and ends on the signal.
 * @see ../🟦️.ts
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🧪️tests/🧫️fixtures/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1,fleetCollectProblemV1}from"../../🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import{BUILD_OUTPUTS_POLICY_V1,buildOutputsPolicyV1,collectBuildOutputsV1,realBuildOutputsPortsV1}from"../🟦️.ts";
import vectors from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};

const HOUR=3_600_000,scratch:string[]=[],policy={...BUILD_OUTPUTS_POLICY_V1,ageMilliseconds:vectors.policy.ageHours*HOUR,logBytes:vectors.policy.logBytes};
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const repository=(now:number)=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fleet-outputs-"));scratch.push(root);
 const times=new Map<string,number>();
 for(const file of vectors.files){
  const path=join(root,...file.path.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x".repeat(file.bytes));
  const at=now-file.ageHours*HOUR;times.set(path,at);
  for(let parent=dirname(path);parent.length>root.length;parent=dirname(parent))times.set(parent,Math.max(times.get(parent)??0,at));
 }
 for(const [path,at] of times)utimesSync(path,new Date(at),new Date(at));
 writeFileSync(join(root,".gitignore"),vectors.gitignore);
 spawnSync("git",["-C",root,"init","-q"]);
 for(const rel of vectors.tracked)spawnSync("git",["-C",root,"add","-f","--",rel]);
 return root;
};
const signal=()=>new AbortController().signal;
const ports=(root:string)=>({...realBuildOutputsPortsV1(root),open:(paths:readonly string[])=>new Map(paths.map(path=>[path,vectors.held[path.slice(root.length+1) as keyof typeof vectors.held]??[]] as [string,number[]]))});

test("the class is a routine class, accepted by the request schema, and the collector of the worker answers for it",()=>{
 expect(P.classes).toContain("build-outputs");expect(P.classes.at(-1)).toBe("build-outputs");
 expect(FLEET_COLLECT_CLASSES_V1).toContain("build-outputs");
 const request=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m13",classes:[...P.classes],dryRun:true,nowMs:1});
 expect(fleetCollectProblemV1("Request",request)).toBeUndefined();
 const all=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m13",classes:[...FLEET_COLLECT_CLASSES_V1].filter(name=>name!=="content-store-unreferenced"),dryRun:false,nowMs:1});
 expect(fleetCollectProblemV1("Request",all)).toBeUndefined();
 expect(Object.keys(realFleetCollectorsV1({root:"/nowhere",environment:{}}))).toContain("build-outputs");
});

test("a dry run lists what it would remove with bytes and keeps what it must with the reason, and removes nothing",async()=>{
 const now=Date.now(),root=repository(now),advanced:number[]=[];
 const out=await collectBuildOutputsV1(root,ports(root),{dryRun:true,signal:signal(),advance:()=>advanced.push(1),nowMs:now,policy});
 expect(out.refusal).toBeUndefined();
 expect(out.items!.map(row=>row.path).sort()).toEqual(["crate/📦️packages/🦀️rust/dist",".🧬semio/🌐hub/site/site-build.log","ticket/🗑️generated/out.txt","lean/.lake/build","wasm/pkg"].sort());
 expect(out.items!.every(row=>row.bytes>0&&["build-output","build-log"].includes(row.reason))).toBe(true);
 expect(out.items![0]!.bytes).toBeGreaterThanOrEqual(out.items!.at(-1)!.bytes);
 expect(out.bytes).toBe(out.items!.reduce((sum,row)=>sum+row.bytes,0));
 const reasons=Object.fromEntries(out.keptItems!.map(row=>[row.path,row.reason]));
 expect(reasons).toMatchObject({"held/dist":"held","fresh/dist":"young","mixed/cargo-artifacts-1":"young","tracked/dist":"tracked","shared/dist":"replicated","src/data.jsonl":"replicated"});
 expect(out.kept!.map(row=>row.reason).sort()).toEqual([...new Set(out.keptItems!.map(row=>row.reason))].sort());
 expect(advanced.length).toBeGreaterThan(0);
 for(const rel of ["crate/📦️packages/🦀️rust/dist","wasm/pkg","lean/.lake/build"])expect(existsSync(join(root,...rel.split("/")))).toBe(true);
});

test("the real run removes exactly the dry-run items and never a tracked, replicated, held or young path",async()=>{
 const now=Date.now(),root=repository(now),dry=await collectBuildOutputsV1(root,ports(root),{dryRun:true,signal:signal(),advance:()=>{},nowMs:now,policy});
 const done=await collectBuildOutputsV1(root,ports(root),{dryRun:false,signal:signal(),advance:()=>{},nowMs:now,policy});
 expect(done.items!.map(row=>row.path).sort()).toEqual(dry.items!.map(row=>row.path).sort());
 for(const row of done.items!)expect(existsSync(join(root,...row.path.split("/")))).toBe(false);
 for(const rel of vectors.scenarios[0]!.expected.survivors!)expect(existsSync(join(root,...rel.split("/"))),rel).toBe(true);
 const again=await collectBuildOutputsV1(root,ports(root),{dryRun:false,signal:signal(),advance:()=>{},nowMs:now,policy});
 expect(again.items).toEqual([]);expect(again.bytes).toBe(0);
});

test("without git's answer nothing is removed and the class refuses with a typed bilingual reason; the signal ends the run",async()=>{
 const now=Date.now(),root=repository(now),silent={...ports(root),ignored:()=>null};
 const refused=await collectBuildOutputsV1(root,silent,{dryRun:false,signal:signal(),advance:()=>{},nowMs:now,policy});
 expect(refused.bytes).toBe(0);expect(refused.refusal?.code).toBe("build-outputs-unverified");expect(refused.refusal?.en).not.toBe(refused.refusal?.de);
 expect(existsSync(join(root,"crate","📦️packages","🦀️rust","dist"))).toBe(true);
 const controller=new AbortController();controller.abort();
 await expect(collectBuildOutputsV1(root,ports(root),{dryRun:false,signal:controller.signal,advance:()=>{},nowMs:now,policy})).rejects.toThrow();
 expect(existsSync(join(root,"crate","📦️packages","🦀️rust","dist"))).toBe(true);
 const mid=new AbortController();let steps=0;
 await expect(collectBuildOutputsV1(root,ports(root),{dryRun:false,signal:mid.signal,advance:()=>{if(++steps===2)mid.abort();},nowMs:now,policy})).rejects.toThrow();
 expect(steps).toBe(2);
});

test("a run the machine starts itself keeps an output of yesterday and takes one of four days, a run a person asked for takes both",async()=>{
 const now=Date.now(),root=mkdtempSync(join(tmpdir(),"semio-fleet-outputs-"));scratch.push(root);
 for(const [name,hours] of [["yesterday",24],["old",96]] as const){
  const folder=join(root,name,"dist"),at=new Date(now-hours*HOUR);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"a.js"),"x");
  utimesSync(join(folder,"a.js"),at,at);utimesSync(folder,at,at);
 }
 writeFileSync(join(root,".gitignore"),"dist\n");spawnSync("git",["-C",root,"init","-q"]);
 const taken=async(unattended:boolean)=>(await collectBuildOutputsV1(root,ports(root),{dryRun:true,signal:signal(),advance:()=>{},nowMs:now,policy:buildOutputsPolicyV1(unattended)})).items!.map(row=>row.path).sort();
 expect(await taken(false)).toEqual(["old/dist","yesterday/dist"]);expect(await taken(true)).toEqual(["old/dist"]);
 const collector=realFleetCollectorsV1({root,environment:process.env})["build-outputs"]!,request={dryRun:true,signal:signal(),report:()=>undefined,advance:()=>undefined};
 expect((await collector({...request,unattended:true})).items!.map(row=>row.path)).toEqual(["old/dist"]);expect((await collector(request)).items!.length).toBe(2);
});
