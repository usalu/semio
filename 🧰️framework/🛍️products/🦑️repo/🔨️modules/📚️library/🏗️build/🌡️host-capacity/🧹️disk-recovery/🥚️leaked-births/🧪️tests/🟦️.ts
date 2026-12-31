/** 🥚️ Contract: a birth or obsolete lane image directory is reaped only when its owner is provably gone; the decision table equals an independent Python model on the fixture and on every combination; the sweep detaches an attached one first and never touches a declared, claimed, held, foreign, young or unreadable one. Scripted ports only
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {DISK_WRITERS_V1} from "../../🟦️.ts";
import {LEAKED_BIRTH_POLICY_V1,OBSOLETE_LAYOUTS_V1,leakedBirthVerdictV1,readLeakedBirthCandidatesV1,realLeakedBirthPortsV1,sweepLeakedBirthsV1,type LeakedBirthCandidateV1,type LeakedBirthFactsV1,type LeakedBirthPortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",model=`import json,sys
rows=json.load(sys.stdin)
def verdict(f):
    if not f["shape"]: return ["keep","not-a-leak-shape"]
    if f["declared"]: return ["keep","declared"]
    if f["entries"]=="foreign": return ["keep","foreign-entry"]
    if f["claimed"]: return ["keep","claimed"]
    if f["attached"] is None: return ["keep","attach-unknown"]
    if f["attached"] and not f["device"]: return ["keep","no-device"]
    if f["holders"]=="unknown": return ["keep","holders-unknown"]
    if f["holders"]=="held": return ["keep","held"]
    if f["idleMs"]<3600000: return ["keep","young"]
    return ["remove","attached-owner-gone" if f["attached"] else "owner-gone"]
print(json.dumps([verdict(row) for row in rows]))
`;
const oracle=(rows:readonly LeakedBirthFactsV1[])=>{const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(rows),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as string[][];};

test("the policy equals the schema",()=>{expect(LEAKED_BIRTH_POLICY_V1).toEqual(schema.policy);});

test("the language-agnostic fixture holds for the table and for the Python model",()=>{
 const facts=fixture.map(row=>row.facts as LeakedBirthFactsV1),expected=oracle(facts);
 fixture.forEach((row,index)=>{const verdict=leakedBirthVerdictV1(row.facts as LeakedBirthFactsV1);expect([verdict.action,verdict.reason],row.name).toEqual([row.action,row.reason]);expect(expected[index],row.name).toEqual([row.action,row.reason]);});
});

test("the table equals the Python model on every combination",()=>{
 const bools=[false,true],rows:LeakedBirthFactsV1[]=[];
 for(const shape of bools)for(const declared of bools)for(const entries of["known","foreign"] as const)for(const claimed of bools)for(const attached of[null,false,true])for(const device of bools)for(const holders of["unknown","free","held"]as const)for(const idleMs of[0,3600000])rows.push({shape,declared,entries,claimed,attached,device,holders,idleMs});
 const expected=oracle(rows);
 rows.forEach((row,index)=>{const verdict=leakedBirthVerdictV1(row);expect([verdict.action,verdict.reason],JSON.stringify(row)).toEqual(expected[index]);});
});

const candidate=(name:string,over:Partial<LeakedBirthCandidateV1>={}):LeakedBirthCandidateV1=>({scope:"birth",name,directory:"/w/.cache/b/"+name,image:"/w/.cache/b/"+name+"/fixed.dmg",mount:"/w/.cache/b/"+name+"/m",shape:true,declared:false,entries:"known",claimed:false,mounted:false,idleMs:7200000,bytes:8589934592,...over});
const scripted=(list:LeakedBirthCandidateV1[],over:Partial<LeakedBirthPortsV1>,calls:string[]):LeakedBirthPortsV1=>({
 candidates:()=>list.filter(row=>!calls.includes("remove "+row.directory)),attached:async()=>[],holders:async()=>({kind:"free"as const}),
 detach:async(device,force)=>{calls.push("detach "+device+(force?" force":""));return true;},remove:async directory=>{calls.push("remove "+directory);},...over,
});

test("an attached idle birth is detached with its stale image path and then removed; a detached one is only removed",async()=>{
 const calls:string[]=[],lines:string[]=[],list=[candidate("birth-a"),candidate("birth-b",{mounted:false})];
 const rows=await sweepLeakedBirthsV1("/w",scripted(list,{attached:async()=>[{image:"/w/.cache/b/t/fixed.dmg",device:"/dev/disk5",mounts:["/w/.cache/b/birth-a/m"]}]},calls),{dryRun:false,language:"en",report:line=>lines.push(line)});
 expect(rows.map(row=>[row.name,row.result,row.reason])).toEqual([["birth-a","removed","attached-owner-gone"],["birth-b","removed","owner-gone"]]);
 expect(calls).toEqual(["detach /dev/disk5","remove /w/.cache/b/birth-a","remove /w/.cache/b/birth-b"]);
 expect(lines.some(line=>line.includes("birth-a")&&line.includes("removed"))).toBe(true);
});

test("a dry run, a held, a young, a declared and a claimed directory, an unreadable table and a failed detach touch nothing",async()=>{
 const calls:string[]=[];
 const dry=await sweepLeakedBirthsV1("/w",scripted([candidate("birth-a")],{},calls),{dryRun:true,language:"both"});
 expect(dry.map(row=>row.result)).toEqual(["would-remove"]);expect(calls).toEqual([]);
 const kept=await sweepLeakedBirthsV1("/w",scripted([candidate("birth-h"),candidate("birth-y",{idleMs:1}),candidate("birth-d",{declared:true}),candidate("birth-c",{claimed:true}),candidate("birth-f",{entries:"foreign"})],{holders:async paths=>paths[0]?.includes("birth-h")?{kind:"held"as const,holders:[]}:{kind:"free"as const}},calls),{dryRun:false,language:"en"});
 expect(kept.map(row=>row.reason)).toEqual(["held","young","declared","claimed","foreign-entry"]);expect(calls).toEqual([]);
 const unreadable=await sweepLeakedBirthsV1("/w",scripted([candidate("birth-u")],{attached:async()=>null},calls),{dryRun:false,language:"en"});
 expect(unreadable[0]!.reason).toBe("attach-unknown");
 const stuck=await sweepLeakedBirthsV1("/w",scripted([candidate("birth-s",{mounted:true})],{attached:async()=>[{image:"/x",device:"/dev/disk6",mounts:["/w/.cache/b/birth-s/m"]}],detach:async()=>false,holders:async()=>({kind:"free"as const})},calls),{dryRun:false,language:"en"});
 expect(stuck[0]).toMatchObject({result:"failed",reason:"detach-failed"});expect(calls.filter(call=>call.startsWith("remove"))).toEqual([]);
});

test("a holder that appears during the detach keeps the directory; at most eight are reaped per sweep; cancellation stops",async()=>{
 const calls:string[]=[];let probes=0;
 const raced=await sweepLeakedBirthsV1("/w",scripted([candidate("birth-r",{mounted:true})],{attached:async()=>[{image:"/x",device:"/dev/disk6",mounts:["/w/.cache/b/birth-r/m"]}],detach:async()=>false,holders:async()=>probes++===0?{kind:"free"as const}:{kind:"held"as const,holders:[]}},calls),{dryRun:false,language:"en"});
 expect(raced[0]).toMatchObject({result:"kept",reason:"held"});
 const many=Array.from({length:10},(_,index)=>candidate("birth-"+index));
 const limited=await sweepLeakedBirthsV1("/w",scripted(many,{},[]),{dryRun:true,language:"en"});
 expect(limited.filter(row=>row.reason==="limit")).toHaveLength(2);
 const controller=new AbortController();controller.abort();
 await expect(sweepLeakedBirthsV1("/w",scripted(many,{},[]),{dryRun:false,language:"en",signal:controller.signal})).rejects.toThrow();
});

test("the file system reading lists the leak names of every scope, obsolete layouts included, marks foreign entries and never lists a plain partition",()=>{
 const root=mkdtempSync(join(tmpdir(),"leaked-births-")),old=new Date(Date.now()-86400000);
 try{
  const make=(path:string,files:string[])=>{mkdirSync(join(root,path),{recursive:true});for(const file of files)writeFileSync(join(root,path,file),"x");utimesSync(join(root,path),old,old);for(const file of files)utimesSync(join(root,path,file),old,old);};
  make(".cache/b/birth-"+"a".repeat(24),["fixed.dmg","image.json"]);make(".cache/b/birth-"+"b".repeat(24),["fixed.dmg","notes.txt"]);make(".cache/b/r",["fixed.dmg"]);make(".cache/b/birth-short",["fixed.dmg"]);
  make(".cache/compiler/darwin/parent-"+"c".repeat(40),["fixed.dmg","image.json","substrate-birth.json"]);make(".cache/compiler/darwin/parent",["fixed.dmg"]);make(".cache/compiler/darwin/parent-short",["fixed.dmg"]);
  make(".cache/x/p",["fixed.dmg","image.json"]);make(".cache/x/p-"+"d".repeat(16),["fixed.dmg","image.json","substrate-birth.json"]);make(".cache/x/p-"+"e".repeat(8),["fixed.dmg"]);make(".cache/x/p-"+"g".repeat(7),["fixed.dmg"]);make(".cache/x/p-"+"f".repeat(41),["fixed.dmg"]);make(".cache/x/other",["fixed.dmg"]);
  const rows=readLeakedBirthCandidatesV1(root);
  expect(rows.map(row=>[row.scope,row.name.slice(0,12),row.entries,row.declared])).toEqual([
   ["birth","birth-aaaaaa","known",false],["birth","birth-bbbbbb","foreign",false],
   ["compiler-lane","parent","known",false],["compiler-lane","parent-ccccc","known",false],
   ["compiler-lane-checkout","p","known",false],["compiler-lane-checkout","p-dddddddddd","known",false],["compiler-lane-checkout","p-eeeeeeee","known",false]
  ]);
  expect(rows.every(row=>row.idleMs>=3600000&&!row.mounted)).toBe(true);
  expect(existsSync(join(root,".cache/b/r"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("every obsolete layout is declared with a reason in both languages and a reclaim: an image sweep scope or a registered disk-recovery writer rooted at its directory",()=>{
 expect(OBSOLETE_LAYOUTS_V1.map(row=>row.directory).sort()).toEqual([".cache/compiler/darwin",".cache/f/code",".cache/x"]);
 for(const row of OBSOLETE_LAYOUTS_V1){
  expect(row.reason.en.length&&row.reason.de.length,row.id).toBeGreaterThan(0);
  if(row.reclaim==="image-sweep"){expect(new RegExp(row.pattern!,"u")).toBeInstanceOf(RegExp);expect(row.entries!.length,row.id).toBeGreaterThan(0);continue;}
  const writer=DISK_WRITERS_V1.find(item=>item.id===row.writer);
  expect(writer?.root,row.id).toBe("{workspace}/"+row.directory);
 }
});

test("an obsolete lane image is detached once its holders are gone and removed, and is only ever detached or removed, never written",async()=>{
 const calls:string[]=[],list=[candidate("p-"+"a".repeat(16),{scope:"compiler-lane-checkout",directory:"/w/.cache/x/p-"+"a".repeat(16),image:"/w/.cache/x/p-"+"a".repeat(16)+"/fixed.dmg",mount:"/w/.cache/x/p-"+"a".repeat(16)+"/m"}),candidate("parent",{scope:"compiler-lane",directory:"/w/.cache/compiler/darwin/parent",image:"/w/.cache/compiler/darwin/parent/fixed.dmg",mount:"/w/.cache/compiler/darwin/parent/m"}),candidate("p-"+"b".repeat(16),{scope:"compiler-lane-checkout",directory:"/w/.cache/x/p-"+"b".repeat(16),image:"/w/.cache/x/p-"+"b".repeat(16)+"/fixed.dmg",mount:"/w/.cache/x/p-"+"b".repeat(16)+"/m"})];
 const held=await sweepLeakedBirthsV1("/w",scripted(list,{attached:async()=>[{image:"/w/.cache/x/p-"+"a".repeat(16)+"/fixed.dmg",device:"/dev/disk7",mounts:["/w/.cache/x/p-"+"a".repeat(16)+"/m"]}],holders:async paths=>paths[0]!.includes("p-bbbb")?{kind:"held"as const,holders:[]}:{kind:"free"as const}},calls),{dryRun:false,language:"en"});
 expect(held.map(row=>[row.name.slice(0,3),row.result,row.reason])).toEqual([["p-a","removed","attached-owner-gone"],["par","removed","owner-gone"],["p-b","kept","held"]]);
 expect(calls).toEqual(["detach /dev/disk7","remove /w/.cache/x/p-"+"a".repeat(16),"remove /w/.cache/compiler/darwin/parent"]);
 expect(calls.every(call=>/^(detach|remove) /u.test(call))).toBe(true);
});

test("the real removal takes a tree with sealed directories and leaves what a link in it points to",async()=>{
 const base=mkdtempSync(join(tmpdir(),"leaked-birth-")),leak=join(base,"birth-sealed"),sealed=join(leak,"m","j","package"),outside=join(base,"outside");
 try{
  mkdirSync(sealed,{recursive:true});mkdirSync(outside);writeFileSync(join(sealed,"index.js"),"x");writeFileSync(join(outside,"kept"),"x");
  symlinkSync(outside,join(leak,"m","link"),process.platform==="win32"?"junction":"dir");
  chmodSync(outside,0o555);chmodSync(sealed,0o555);chmodSync(join(leak,"m","j"),0o555);
  await realLeakedBirthPortsV1().remove(leak);
  expect(existsSync(leak)).toBe(false);expect(existsSync(join(outside,"kept"))).toBe(true);
  if(process.platform!=="win32")expect(statSync(outside).mode&0o777).toBe(0o555);
 }finally{chmodSync(outside,0o755);if(existsSync(sealed)){chmodSync(join(leak,"m","j"),0o755);chmodSync(sealed,0o755);}rmSync(base,{recursive:true,force:true});}
});
