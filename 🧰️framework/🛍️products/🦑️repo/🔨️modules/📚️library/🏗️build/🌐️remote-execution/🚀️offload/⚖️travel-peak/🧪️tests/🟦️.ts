/** ⚖️ Contract: an offloaded unit travels with the first size that is known (own measurement, else a large enough measurement under another profile, else the capped prediction of the capacity gate, else 3 GB, never 0), a check never pulls down the library of its crate, a killed unit is offered higher than what failed until a complete run replaces the bound, and a machine takes one large unit at a time, so a made-up fleet of two 16 GB machines never holds two 7 GB units on one. A Python model decides the sizes and the fleet.
 * @see ./🔣️.json, ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadAtLeastMegabytesV1,offloadTravelPeakV1} from "../🟦️.ts";
import {readUnitPeakV1,writeUnitPeakAtLeastV1,writeUnitPeakV1} from "../../🚦️admission/🟦️.ts";
import {unitPeakKeyV1,unitProfileKeyV1} from "../../🪪️profile/🟦️.ts";
import {evaluateRemoteExecutionAdmissionV1,type RemoteExecutionHostViewV1} from "../../../🌡️load/🟦️.ts";
import {remoteExecutionLeaseMegabytesV1} from "../../../🛰️agent/🎟️lease/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../🌡️host-capacity/🟦️.ts";
import {writeCargoPeakHintV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";
const model=`
import json,math,sys
fixtures,row=json.load(sys.stdin)
margin=lambda value:min(16384,max(64,math.ceil(value*125/100)))
if "steps" in row:
    machine_=row.get("machine") or fixtures["machine"]
    total,room=machine_["totalMegabytes"],machine_["spareMegabytes"]
    large=lambda size:size*10000>=total*3750
    held=[list(h) for h in row["held"]]
    placed=[]
    for step in row["steps"]:
        for name,machine in zip("ab",held):
            if large(step) and any(large(size) for size in machine): continue
            if (0 if row.get("used") else sum(machine))+step>room: continue
            machine.append(step); placed.append(name); break
        else: placed.append("sender")
    print(json.dumps(placed))
else:
    links=row["kind"]!="library"
    floor=0 if not links else 6144 if row["kind"]=="debug-test" else 3072
    hint=None if row["hint"] is None else {"megabytes":max(floor,min(row["hint"],6144)),"source":"predicted"}
    if row["own"] is not None:
        if links and not row["summed"]: found={"megabytes":max(margin(row["own"]),min(margin(2*row["own"]),floor)),"source":"measured-largest-process"}
        else: found={"megabytes":margin(row["own"]),"source":"measured"}
        if hint and row["hintNewer"] and hint["megabytes"]>found["megabytes"]: found=hint
    elif row["other"] is not None and margin(row["other"])>3072: found={"megabytes":margin(row["other"]),"source":"measured-other-profile"}
    else: found=hint or {"megabytes":floor or 3072,"source":"default"}
    print(json.dumps(found))
`;
const decided=(row:object):unknown=>{const answer=spawnSync(python,["-I","-c",model],{input:JSON.stringify([fixtures,row]),encoding:"utf8",timeout:20000});expect(answer.status,answer.stderr).toBe(0);return JSON.parse(answer.stdout);};
const scratch=():string=>{const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});return mkdtempSync(join(base,"travel-peak-"));};

const library=["--crate-name",fixtures.crate,"--crate-type","lib","--emit=dep-info,metadata,link","-C","opt-level=3"],check=["--crate-name",fixtures.crate,"--crate-type","lib","--emit=dep-info,metadata","-C","opt-level=3"];
function unit(args:readonly string[],root:string,hints:string){
 return offloadTravelPeakV1({root,crate:fixtures.crate,profile:unitProfileKeyV1(args),types:["lib"],target:undefined,args,environment:{CARGO_PKG_NAME:fixtures.package,SEMIO_HOST_CAPACITY_DIRECTORY:hints}});
}

for(const row of fixtures.sizes)test(row.id,()=>{
 expect(decided(row)).toEqual(row.expected);
 const args=row.kind==="library"?library:row.kind==="binary"?["--crate-name",fixtures.crate,"--crate-type","bin","--emit=dep-info,link","-C","opt-level=3"]:["--crate-name",fixtures.crate,"--test","--emit=dep-info,link","-C","debuginfo=2"];
 const root=scratch(),hints=scratch(),key=unitPeakKeyV1(fixtures.crate,args),other=unitPeakKeyV1(fixtures.crate,["-C","opt-level=0"]),age=(path:string,seconds:number)=>utimesSync(path,seconds,seconds);
 try{
  if(row.hint!==null){writeCargoPeakHintV1(hints,"linked",fixtures.package,row.hint);age(join(hints,"cargo-peak-hints","linked",fixtures.package+".json"),row.hintNewer?2000:1000);}
  if(row.damaged){mkdirSync(join(hints,"cargo-peak-hints","linked"),{recursive:true});writeFileSync(join(hints,"cargo-peak-hints","linked",fixtures.package+".json"),"{");}
  if(row.own!==null){writeUnitPeakV1(root,key,row.own,1,false,row.summed);age(join(root,"c",key+".peak"),row.hintNewer?1000:2000);}
  if(row.other!==null)writeUnitPeakV1(root,other,row.other,1);
  expect(unit(args,root,hints)).toEqual(row.expected as never);
 }finally{for(const folder of[root,hints])rmSync(folder,{recursive:true,force:true});}
});

test("a check of a crate keeps its evidence apart and never pulls down the library",()=>{
 const root=scratch(),hints=scratch();
 try{
  expect(unitProfileKeyV1(check)).not.toBe(unitProfileKeyV1(library));
  expect(unitProfileKeyV1(["--crate-type","bin","-C","opt-level=3"])).not.toBe(unitProfileKeyV1(library));
  expect(unitProfileKeyV1(["-C","opt-level=3"])).toBe(unitProfileKeyV1(library));
  writeUnitPeakV1(root,unitPeakKeyV1(fixtures.crate,library),7168,1);
  for(let run=0;run<3;run++)writeUnitPeakV1(root,unitPeakKeyV1(fixtures.crate,check),400,1);
  expect(unit(library,root,hints)).toEqual({megabytes:8960,source:"measured"});
 }finally{for(const folder of[root,hints])rmSync(folder,{recursive:true,force:true});}
});

test("a local run never pulls down a figure a worker measured over the whole tree",()=>{
 const root=scratch(),hints=scratch(),key=unitPeakKeyV1(fixtures.crate,library);
 try{
  writeUnitPeakV1(root,key,7168,1,false,true);
  for(let run=0;run<3;run++)writeUnitPeakV1(root,key,3000,1);
  expect(readUnitPeakV1(root,key,1)).toBe(7168);
 }finally{for(const folder of[root,hints])rmSync(folder,{recursive:true,force:true});}
});

test("a unit a worker ended is offered higher than what failed until a complete run replaces the bound",()=>{
 const root=scratch(),hints=scratch(),key=unitPeakKeyV1(fixtures.crate,library),{placed,observed,atLeast,then,measured}=fixtures.killed;
 try{
  expect(offloadAtLeastMegabytesV1(placed,observed)).toBe(atLeast);expect(atLeast).toBeGreaterThan(observed);
  expect(offloadAtLeastMegabytesV1(placed,undefined)).toBeGreaterThan(placed);
  writeUnitPeakAtLeastV1(root,key,atLeast,1);
  expect(unit(library,root,hints)).toEqual({megabytes:atLeast,source:"at-least"});
  writeUnitPeakV1(root,key,then,1);
  expect(readUnitPeakV1(root,key,1)).toBe(then);
  expect(unit(library,root,hints)).toEqual({megabytes:measured,source:"measured"});
 }finally{for(const folder of[root,hints])rmSync(folder,{recursive:true,force:true});}
});

for(const row of fixtures.fleet)test(row.id,()=>{
 expect(decided(row)).toEqual(row.expected);
 const machine=(row as {machine?:typeof fixtures.machine}).machine??fixtures.machine;
 const view:RemoteExecutionHostViewV1={host:{version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:machine.totalMegabytes,availableMegabytes:machine.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null},grants:[],waiters:[]} as never;
 const held=row.held.map(sizes=>[...sizes]);
 expect(evaluateRemoteExecutionAdmissionV1({view,running:0,concurrency:8,nowMs:Date.now(),megabytes:768,held:[]}).spareMegabytes,"the room of an empty machine").toBe(machine.spareMegabytes);
 const placed=row.steps.map(megabytes=>{
  const at=held.findIndex(sizes=>evaluateRemoteExecutionAdmissionV1({view,running:sizes.length,concurrency:8,nowMs:Date.now(),megabytes,held:sizes.map(size=>({megabytes:size,usedMegabytes:(row as {used?:boolean}).used===true?size:0}))}).admission.admit);
  if(at<0)return "sender";held[at]!.push(megabytes);return "ab"[at]!;
 });
 expect(placed).toEqual(row.expected);
});

test("a sender that names no size is reserved the flat build size, a named size is reserved as it travels",()=>{
 expect(remoteExecutionLeaseMegabytesV1({megabytes:0},BUILD_HOST_CAPACITY_POLICY_V1)).toBe(2048);
 expect(remoteExecutionLeaseMegabytesV1({megabytes:8960},BUILD_HOST_CAPACITY_POLICY_V1)).toBe(8960);
});
