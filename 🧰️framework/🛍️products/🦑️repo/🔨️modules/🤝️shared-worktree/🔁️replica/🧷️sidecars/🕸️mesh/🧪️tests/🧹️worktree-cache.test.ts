/** 🧹️ Contract: the mesh collector reclaims the worktree cache that the declared ledger collection misses: folders of the native cache root that no ledger area declares go by priority (oldest first above the hard floor, biggest first below it, until the target is met) unless a live process holds them, they are young, mounted, claimed or protected, and a runaway file of a declared area is emptied by its apparent size, which a sparse file hides from the allocated blocks; Python decides the same table independently.
 * @see ./🧫️fixtures/🧹️worktree-cache.json
 * @see ./🐍️oracle/🧹️worktree-cache.py */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {meshCollectLedgerV1,meshCollectUndeclaredV1,meshPolicyV1,meshUndeclaredCacheV1} from "../🟨️.mjs";
import fixture from "./🧫️fixtures/🧹️worktree-cache.json" with {type:"json"};
import shipped from "../../../../../📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"mesh-worktree-cache-"));scratch.push(path);return path;};
const policy={...meshPolicyV1.disk,emergency:{...meshPolicyV1.disk.emergency,worktreeCacheAgeMilliseconds:fixture.policy.emergencyAgeMs,worktreeCacheMinimumBytes:fixture.policy.emergencyMinimumBytes}};
const ledgerOf=(worktree:string,areas:readonly object[])=>{
 const file=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(dirname(file),{recursive:true});
 writeFileSync(file,JSON.stringify({roots:{native:{directory:".cache",undeclaredUnusedAgeMs:fixture.ledger.unusedAgeMs,undeclaredQuietMs:fixture.ledger.quietMs,ignored:fixture.ledger.ignored}},areas}));
};
const lines=(directory:string)=>readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));

test("Python decides every case of the fixture like the sweep expects",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle","🧹️worktree-cache.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");expect(run.status).toBe(0);
});

test("the ledger rule names the root, the claimed segments and the names that are never touched",()=>{
 const worktree=temporary();
 ledgerOf(worktree,fixture.ledger.claimed.map(name=>({id:name,root:"native",kind:"tree",directory:name})));
 const rule=meshUndeclaredCacheV1(worktree)!;
 expect(rule.directory).toBe(join(worktree,".cache"));
 expect([...rule.claimed].sort()).toEqual([...fixture.ledger.claimed].sort());
 expect([...rule.kept].sort()).toEqual(["b","c","f"]);
 expect(rule.unusedAgeMs).toBe(fixture.ledger.unusedAgeMs);
 expect(meshUndeclaredCacheV1(temporary())).toBeUndefined();
});

for(const row of fixture.cases)test(`undeclared cache sweep: ${row.name}`,()=>{
 const worktree=temporary(),directory=temporary(),now=Date.now();
 ledgerOf(worktree,fixture.ledger.claimed.map(name=>({id:name,root:"native",kind:"tree",directory:name})));
 const held:string[]=[],mounted:string[]=[];
 for(const entry of row.entries){
  const folder=join(worktree,".cache",entry.name),file=join(folder,"data");mkdirSync(folder,{recursive:true});writeFileSync(file,Buffer.alloc(entry.bytes,1));
  const at=new Date(now-entry.idleMinutes*60_000);utimesSync(file,at,at);utimesSync(folder,at,at);
  if((entry as {held?:boolean}).held)held.push(file);if((entry as {mounted?:boolean}).mounted)mounted.push(folder);
 }
 const removed=()=>existsSync(join(directory,"collect.jsonl"))?lines(directory).filter(line=>line.state==="removed").reduce((sum,line)=>sum+line.bytes,0):0;
 const ports={free:()=>0,mounted:(path:string)=>mounted.includes(path),emergency:{open:()=>held.map(path=>({pid:2_000_000_000,command:"holder",fd:"3",path}))}};
 const answer=meshCollectUndeclaredV1(directory,worktree,now,now+60_000,ports as never,()=>false,row.emergency,()=>row.targetBytes!==null&&removed()>=row.targetBytes,process.env,policy);
 const gone=row.entries.filter(entry=>!existsSync(join(worktree,".cache",entry.name))).map(entry=>entry.name);
 expect(gone.sort()).toEqual([...row.expect.removed].sort());
 const log=lines(directory);
 expect(log.filter(line=>line.state==="removed").map(line=>line.path)).toEqual(row.expect.removed);
 const reasons=Object.fromEntries(log.filter(line=>line.state==="kept").map(line=>[line.path,/idle|written/u.test(line.en)?"idle":/mount/u.test(line.en)?"mount":/holds/u.test(line.en)?"held":line.en]));
 expect(reasons).toEqual(row.expect.kept);
 for(const name of row.expect.untouched)expect(existsSync(join(worktree,".cache",name))).toBe(true);
 expect(answer.bytes).toBeGreaterThan(0);
});

for(const emergency of [false,true])test(`the shipped ledger keeps the folders of a person ${emergency?"below the hard floor":"after the ledger age"}, while a neighbour of the same size and age goes`,()=>{
 const worktree=temporary(),directory=temporary(),now=Date.now(),ledger=join(worktree,...meshPolicyV1.disk.cacheLedger),names=["live-tree","native-mcp","fleet-view-tests","unknown-tree"];
 mkdirSync(dirname(ledger),{recursive:true});writeFileSync(ledger,JSON.stringify(shipped));
 for(const name of names){const file=join(worktree,".cache",name,"unsaved","data"),at=new Date(now-(emergency?60:30*24*60)*60_000);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,Buffer.alloc(fixture.policy.emergencyMinimumBytes*2,1));for(const path of [file,dirname(file),dirname(dirname(file))])utimesSync(path,at,at);}
 meshCollectUndeclaredV1(directory,worktree,now,now+60_000,{free:()=>0,mounted:()=>false,emergency:{open:()=>[]}} as never,()=>false,emergency,()=>false,process.env,policy);
 expect(names.map(name=>existsSync(join(worktree,".cache",name,"unsaved","data")))).toEqual([true,true,true,false]);
 expect(lines(directory).map(line=>line.path)).toEqual(["unknown-tree"]);
});

test("the sweep stops at the deadline and on cancellation and removes nothing then",()=>{
 const worktree=temporary(),directory=temporary(),now=Date.now(),file=join(worktree,".cache","old","data");
 ledgerOf(worktree,[]);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"x");const at=new Date(now-30*86_400_000);utimesSync(file,at,at);utimesSync(dirname(file),at,at);
 const ports={free:()=>0,mounted:()=>false,emergency:{open:()=>[]}};
 expect(meshCollectUndeclaredV1(directory,worktree,now,now+60_000,ports as never,()=>true,false).note).toBe("cancelled");
 expect(existsSync(dirname(file))).toBe(true);
 expect(meshCollectUndeclaredV1(directory,worktree,now,now+60_000,ports as never,()=>false,false).bytes).toBeGreaterThan(0);
 expect(existsSync(dirname(file))).toBe(false);
});

test("a file of a declared area that exceeds its budget by apparent size is emptied even when it is sparse",()=>{
 const worktree=temporary(),directory=temporary();
 ledgerOf(worktree,[{id:"todo-index",root:"native",kind:"tree",directory:"t",budget:{bytes:fixture.oversize.budgetBytes},collect:{unusedAgeMs:86_400_000,quietMs:600_000,custody:"quiet"}}]);
 const folder=join(worktree,".cache","t");mkdirSync(folder,{recursive:true});
 for(const row of fixture.oversize.rows){const file=join(folder,row.name);writeFileSync(file,row.sparse?"x":Buffer.alloc(row.apparentBytes,1));if(row.sparse)truncateSync(file,row.apparentBytes);}
 const answer=meshCollectLedgerV1(directory,worktree,Date.now(),Date.now()+60_000,{mounted:()=>false} as never,()=>false,true);
 for(const row of fixture.oversize.rows)expect(lstatSync(join(folder,row.name)).size===0,row.name).toBe(row.expect==="emptied");
 expect(lines(directory).filter(line=>line.state==="ledger-truncated").map(line=>line.path).sort()).toEqual(fixture.oversize.rows.filter(row=>row.expect==="emptied").map(row=>row.name).sort());
 expect(answer.files).toBe(2);
});
