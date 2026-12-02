/** 🔒️ Contract: a lease is held by exactly one live process at a time: racing processes produce one winner, a lease of a dead process is reclaimed by exactly one of its racers, a release never removes a lease another process holds, and whatever rewrites a lane in place refuses while a live process holds it. An independent Python evaluator answers the same scenario table.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
import {snapshotLeaseGuardV1,snapshotLeaseOwnerV1,snapshotLeaseSweepV1,snapshotLeaseTakeV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),module=join(here,"../🟦️.ts"),suffix=".lock";
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-lease-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const plant=(base:string,name:string,owner:string|undefined)=>{mkdirSync(join(base,name+suffix),{recursive:true});if(owner!==undefined)writeFileSync(join(base,name+suffix,"owner"),owner);};
const racer=(directory:string,base:string,hold:number)=>{
 const script=join(directory,"racer.ts");
 writeFileSync(script,`import {snapshotLeaseTakeV1} from ${JSON.stringify(module)};const release=snapshotLeaseTakeV1(${JSON.stringify(base)},"lane",${JSON.stringify(suffix)},process.pid,false);process.stdout.write(release===undefined?"lost":"won");if(release!==undefined)await new Promise(done=>setTimeout(done,${hold}));release?.();`);
 return script;
};
const race=(script:string,count:number):Promise<string[]>=>Promise.all(Array.from({length:count},()=>new Promise<string>(done=>{let out="";const child=spawn(process.execPath,[script],{stdio:["ignore","pipe","inherit"]});child.stdout.on("data",chunk=>{out+=chunk;});child.on("close",()=>done(out));})));

test("racing processes produce exactly one winner of a free lease",scratch(async directory=>{
 const base=join(directory,"base"),results=await race(racer(directory,base,1500),8);
 expect(results.filter(row=>row==="won")).toHaveLength(1);expect(results.filter(row=>row==="lost")).toHaveLength(7);
}));

test("racing processes produce exactly one reclaimer of the lease of a dead process",scratch(async directory=>{
 const base=join(directory,"base");plant(base,"lane","999999");
 const results=await race(racer(directory,base,1500),8);
 expect(results.filter(row=>row==="won")).toHaveLength(1);
}));

test("the scenario table is answered the same by the lease and by an independent Python evaluator",scratch(directory=>{
 const live=process.ppid,base=join(directory,"base"),own:Record<string,string>={};
 for(const row of fixture.scenarios){
  const name=row.name.replace(/[^a-z]+/gu,"-");rmSync(join(base,name+suffix),{recursive:true,force:true});
  if(row.owner!=="none")plant(base,name,row.owner==="dead"?"999999":row.owner==="live"?String(live):row.owner==="self"?String(process.pid):undefined);
  const release=snapshotLeaseTakeV1(base,name,suffix,process.pid,row.reentrant);own[row.name]=release===undefined?"busy":"taken";release?.();
  expect(own[row.name],row.name).toBe(row.expect);
 }
 const oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),String(live),String(process.pid)],{encoding:"utf8"});
 expect(JSON.parse(oracle.stdout)).toEqual(own);
}));

test("a release never removes a lease another process has taken over, and the owner is visible while held",scratch(directory=>{
 const base=join(directory,"base"),release=snapshotLeaseTakeV1(base,"lane",suffix,process.pid)!;
 expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.pid);
 writeFileSync(join(base,"lane"+suffix,"owner"),String(process.ppid));
 release();expect(existsSync(join(base,"lane"+suffix))).toBe(true);expect(snapshotLeaseOwnerV1(base,"lane",suffix)).toBe(process.ppid);
}));

test("a lease never appears without its owner: the staging folder is renamed whole",scratch(directory=>{
 const base=join(directory,"base"),release=snapshotLeaseTakeV1(base,"lane",suffix,process.pid)!;
 expect(readFileSync(join(base,"lane"+suffix,"owner"),"utf8")).toBe(String(process.pid));release();
 expect(existsSync(join(base,"lane"+suffix))).toBe(false);
}));

test("the guard runs the work under a lease and refuses while a live process holds it",scratch(async directory=>{
 const base=join(directory,"base");let inside:number|undefined;
 await snapshotLeaseGuardV1(base,"lane",suffix,async()=>{inside=snapshotLeaseOwnerV1(base,"lane",suffix);});
 expect(inside).toBe(process.pid);expect(existsSync(join(base,"lane"+suffix))).toBe(false);
 plant(base,"held",String(process.ppid));
 await expect(snapshotLeaseGuardV1(base,"held",suffix,async()=>"x")).rejects.toThrow("snapshot-lane-busy: held");
 expect(snapshotLeaseOwnerV1(base,"held",suffix)).toBe(process.ppid);
}));

test("the sweep removes the leftovers of a crashed taker and nothing else",scratch(directory=>{
 const base=join(directory,"base");mkdirSync(join(base,".lane.1.ab.new"),{recursive:true});mkdirSync(join(base,".lane.1.ab.dead"),{recursive:true});plant(base,"lane",String(process.pid));
 snapshotLeaseSweepV1(base,Date.now()+2*3600_000);
 expect([existsSync(join(base,".lane.1.ab.new")),existsSync(join(base,".lane.1.ab.dead")),existsSync(join(base,"lane"+suffix))]).toEqual([false,false,true]);
}));
