/** 🗂️ Law: the class `source-snapshots` removes only idle source cuts beyond the newest, keeps every held or unknown one and says why, changes nothing in a dry run, touches nothing beside the cuts and states what it can free as a range and what it freed as measured; on invented folders only.
 * @see ../../🗂️source-snapshots/🟦️.ts, ./🔣️.json, ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,constants,existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectSourceSnapshotsV1,sourceCutSizeV1,sourceSnapshotOpenPathsV1,type SourceSnapshotsPortsV1} from "../../🗂️source-snapshots/🟦️.ts";
import {fleetCollectLinesV1} from "../../⌨️command/🟦️.ts";
import {FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1,fleetCollectTextV1} from "../../🟦️.ts";
import {snapshotLeaseTakeV1} from "../../../📸️snapshot/🔒️lease/🟦️.ts";
import {snapshotLaneReaderEnterV1} from "../../../📸️snapshot/👁️lane-readers/🟦️.ts";
import {checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import shortSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import corpus from "./🔣️.json";

const scratch:string[]=[],HOUR=3_600_000,protocol=checkoutSnapshotProtocolV1(),signal=new AbortController().signal;
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const oracle=(argument:string[],input:unknown)=>{const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),...argument],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const age=(path:string,hours:number)=>{const at=new Date(Date.now()-hours*HOUR);utimesSync(path,at,at);};
const id=(name:string)=>name.padEnd(protocol.idCharacters,"0");

async function machine(listing:"known"|"unknown"="known"){
 const root=realpathSync(mkdtempSync(join(tmpdir(),"cuts-")));scratch.push(root);
 const workspace=join(root,"workspace"),environment={[shortSchema.definitions.Protocol.const.shortBase.variable]:join(root,"home")},cuts=checkoutSnapshotBaseV1(workspace,environment),parent=join(cuts,".."),lanes=join(parent,"s");
 mkdirSync(workspace,{recursive:true});mkdirSync(lanes,{recursive:true});mkdirSync(cuts,{recursive:true});
 const open:string[]=[],mounts:string[]=[],releases:(()=>void)[]=[];
 for(const row of corpus.lanes){
  const folder=join(lanes,row.name);mkdirSync(folder);writeFileSync(join(folder,"file"),randomBytes(8192));age(folder,row.ageHours);
  if(row.state==="open")open.push(join(folder,"file"));
  if(row.state==="mount")mounts.push(join(folder,"volume"));
  if(row.state==="lease")releases.push((await snapshotLeaseTakeV1(lanes,row.name,".lock",process.pid))!);
  if(row.state==="reader")releases.push(snapshotLaneReaderEnterV1(lanes,row.name)!);
 }
 for(const row of corpus.cuts){
  const folder=join(cuts,id(row.name));mkdirSync(folder);writeFileSync(join(folder,"file"),randomBytes(8192));
  if(row.state!=="no-receipt"){const receipt=join(folder,protocol.receiptName);writeFileSync(receipt,"{}");age(receipt,row.ageHours);}
  if(row.state==="open")open.push(folder);
  if(row.state==="mount")mounts.push(folder);
  if(row.state==="lease"){const holders=join(cuts,protocol.holdersName,id(row.name));mkdirSync(holders,{recursive:true});writeFileSync(join(holders,String(process.pid)),"");}
 }
 for(const other of["st-agent-000001","pool-1","warm-1"]){mkdirSync(join(parent,other));writeFileSync(join(parent,other,"file"),"mine");age(join(parent,other),900);}
 let asked=0;
 const ports:SourceSnapshotsPortsV1={workspace,environment,lanes:async()=>lanes,cuts:()=>cuts,retired:()=>[],openPaths:()=>listing==="unknown"?undefined:open,mounts:()=>mounts,free:()=>1000+4096*asked++,size:sourceCutSizeV1,now:Date.now};
 const tree=()=>readdirSync(parent,{recursive:true,encoding:"utf8"}).filter(path=>!path.startsWith(".")).sort();
 return{ports,lanes,cuts,parent,tree,done:()=>{for(const release of releases)release();}};
}
const decisions=(outcome:Awaited<ReturnType<typeof collectSourceSnapshotsV1>>)=>{
 const answer={s:{} as Record<string,string>,c:{} as Record<string,string>};
 const put=(path:string,reason:string)=>{if(/^[sc]\//u.test(path))answer[path[0] as "s"|"c"][path.slice(2).replace(path[0]==="c"?/0+$/u:/$^/u,"")]=reason;};
 for(const row of outcome.keptItems??[])put(row.path,row.reason);
 for(const row of outcome.items??[])put(row.path,"gone");
 return answer;
};

test("a dry run names what would go and why the rest stays, as the Python model does, and changes nothing",async()=>{
 const box=await machine();
 try{
  const before=box.tree(),outcome=await collectSourceSnapshotsV1(box.ports,{dryRun:true,signal});
  expect(decisions(outcome)).toEqual(oracle([],corpus));
  expect(box.tree()).toEqual(before);
  const range=outcome.keptItems!.find(row=>row.reason==="cut-estimate"||row.reason==="cut-upper-bound")!;
  expect(outcome.bytes).toBeLessThanOrEqual(range.bytes);expect(range.path).toContain(" .. ");
  expect(outcome.keptItems!.some(row=>row.reason==="cut-measured")).toBe(false);
 }finally{box.done();}
});

test("the lines of a dry run state the range as a figure of its own, not as a kept cut",async()=>{
 const box=await machine();
 try{
  const outcome=await collectSourceSnapshotsV1(box.ports,{dryRun:true,signal}),row={class:"source-snapshots",state:"dry-run" as const,bytes:outcome.bytes,kept:outcome.kept!,items:outcome.items!,keptItems:outcome.keptItems!};
  const lines=fleetCollectLinesV1("en",{target:"g1-m01",state:"done",result:{dryRun:true,classes:[row],bytes:outcome.bytes,durationMs:1}} as never);
  const facts=lines.filter(line=>line.includes(" .. "));
  expect(facts).toHaveLength(1);expect(facts[0]).not.toMatch(/^\s*kept/u);expect(lines.filter(line=>line.includes("s/old-1"))).toHaveLength(1);
 }finally{box.done();}
});

test("a run removes exactly what the dry run named, nothing beside the cuts, and answers the measured bytes",async()=>{
 const box=await machine();
 try{
  const expected=oracle([],corpus) as {s:Record<string,string>;c:Record<string,string>},outcome=await collectSourceSnapshotsV1(box.ports,{dryRun:false,signal});
  expect(decisions(outcome)).toEqual(expected);
  for(const [name,reason] of Object.entries(expected.s))expect(existsSync(join(box.lanes,name,"file")),name).toBe(reason!=="gone");
  for(const [name,reason] of Object.entries(expected.c))expect(existsSync(join(box.cuts,id(name),"file")),name).toBe(reason!=="gone");
  for(const other of["st-agent-000001","pool-1","warm-1"])expect(existsSync(join(box.parent,other,"file")),other).toBe(true);
  expect(outcome.bytes).toBe(4096);expect(outcome.keptItems!.find(row=>row.reason==="cut-measured")!.bytes).toBe(4096);
 }finally{box.done();}
});

test("open files that cannot be listed keep every cut",async()=>{
 const box=await machine("unknown");
 try{
  const before=box.tree(),outcome=await collectSourceSnapshotsV1(box.ports,{dryRun:false,signal});
  expect(outcome.items).toEqual([]);expect(box.tree()).toEqual(before);
  expect(outcome.kept!.map(row=>[row.reason,row.count])).toEqual([["cut-unknown",corpus.lanes.length+corpus.cuts.length]]);
 }finally{box.done();}
});

test.skipIf(process.platform==="win32")("the listing of open files names a file this process holds",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"open-")));scratch.push(root);
 const path=join(root,"held"),handle=await import("node:fs/promises").then(module=>module.open(path,"w"));
 try{expect(sourceSnapshotOpenPathsV1()).toContain(path);}finally{await handle.close();}
});

test.skipIf(process.platform!=="darwin")("a clone counts as nothing of its own, as getattrlist through Python says",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"clone-")));scratch.push(root);
 const shared=join(root,"shared"),alone=join(root,"alone");mkdirSync(shared);mkdirSync(alone);
 writeFileSync(join(shared,"a"),randomBytes(1<<20));copyFileSync(join(shared,"a"),join(shared,"b"),constants.COPYFILE_FICLONE_FORCE);writeFileSync(join(alone,"a"),randomBytes(1<<20));
 const files=[join(shared,"a"),join(shared,"b"),join(alone,"a")],own=oracle(["private"],files) as number[];
 const cloned=await sourceCutSizeV1(shared,signal),single=await sourceCutSizeV1(alone,signal);
 expect([cloned.atLeast,single.atLeast]).toEqual([own[0]!+own[1]!,own[2]!]);
 expect(cloned.atLeast).toBe(0);expect(cloned.atMost).toBeGreaterThanOrEqual(2<<20);expect(single.atLeast).toBe(single.atMost);
});

test("the class is asked for by name only and every reason is told in English and German",()=>{
 expect(FLEET_COLLECT_CLASSES_V1 as readonly string[]).toContain("source-snapshots");
 expect(FLEET_COLLECT_POLICY_V1.explicitClasses as readonly string[]).toContain("source-snapshots");
 expect(FLEET_COLLECT_POLICY_V1.pressure.classes as readonly string[]).not.toContain("source-snapshots");
 for(const language of["en","de"] as const)for(const name of["idle","lease","in-use","newest","young","mount","reader","busy","named","unknown","estimate","upper-bound","measured"])expect(fleetCollectTextV1(language,`reason.cut-${name}`),name).not.toContain(`reason.cut-${name}`);
});
