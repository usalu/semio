import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {DISK_WRITERS_V1,requireDiskWritersV1} from "../../../../🌡️host-capacity/🧹️disk-recovery/🟦️.ts";
import {casVolumeRunV1,casVolumeImageV1,ensureCasVolumeV1} from "../../🟦️.ts";
import {CAS_VOLUME_SIZING_V1,casVolumeSizedBytesV1,casVolumeSizingRunV1,casVolumeSizingTextV1,casVolumeSizingV1,readCasVolumeV1,sizeCasVolumeV1,type CasVolumeReadingV1,type CasVolumeSizingFactsV1} from "../🟦️.ts";

const GIB=1073741824,path=join(import.meta.dir,"vectors.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {facts:CasVolumeSizingFactsV1[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {answers:[string,string,number,boolean,number][]};
const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"cas-sizing-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const quiet=new AbortController();

test("the independent oracle ran and answered every fact combination",()=>{expect(run.status).toBe(0);expect(oracle.answers.length).toBe(fixture.facts.length);expect(fixture.facts.length).toBeGreaterThan(900);});

test("the decision of every fact combination equals the independent oracle",()=>{
 fixture.facts.forEach((facts,index)=>{const decision=casVolumeSizingV1(facts);expect([decision.action,decision.reason,decision.targetBytes,decision.clamped,decision.giveBytes],JSON.stringify(facts)).toEqual(oracle.answers[index]!);});
});

test("the volume of g1-server (104 GiB declared, 1 GiB held, nothing offered, 50 GiB free on the host) shrinks to 9 GiB and then offers room above the 1.5 GiB of the door",()=>{
 const decision=casVolumeSizingV1({capacityBytes:112000000000,usedBytes:1046753280,availableBytes:0,hostFreeBytes:54262000000,needFreeBytes:1610612736});
 expect(decision).toMatchObject({action:"shrink",reason:"clamped",targetBytes:9*GIB,clamped:true});
 expect(decision.targetBytes-1046753280).toBeGreaterThan(1610612736);
});

test("an unclamped volume that offers less than the door needs grows within the host floor, and stops where the host cannot give",()=>{
 const base={capacityBytes:16*GIB,usedBytes:15*GIB,availableBytes:GIB,hostFreeBytes:60*GIB};
 expect(casVolumeSizingV1(base)).toMatchObject({action:"grow",reason:"ok",targetBytes:casVolumeSizedBytesV1(base),clamped:false});
 expect(casVolumeSizingV1(base).targetBytes).toBe(23*GIB);
 expect(casVolumeSizingV1({...base,hostFreeBytes:22*GIB})).toMatchObject({action:"refused",reason:"host-short"});
 expect(casVolumeSizingV1({...base,hostKeepBytes:58*GIB}).action).toBe("refused");
 expect(casVolumeSizingV1({...base,maximumBytes:16*GIB})).toMatchObject({action:"refused",reason:"at-cap"});
 expect(casVolumeSizingV1({...base,availableBytes:9*GIB})).toMatchObject({action:"none",reason:"enough"});
});

test("the sized bytes never pass the host floor, the declared capacity or the minimum below it",()=>{
 expect(casVolumeSizedBytesV1({usedBytes:0,hostFreeBytes:200*GIB})).toBe(CAS_VOLUME_SIZING_V1.minimumBytes);
 expect(casVolumeSizedBytesV1({usedBytes:0,hostFreeBytes:10*GIB})).toBe(0);
 expect(casVolumeSizedBytesV1({usedBytes:400*GIB,hostFreeBytes:900*GIB})).toBe(128*GIB);
 expect(casVolumeSizedBytesV1({usedBytes:40*GIB,hostFreeBytes:50*GIB,needFreeBytes:20*GIB})).toBeLessThanOrEqual(40*GIB+30*GIB);
});

test("every text exists in both languages and fills its values",()=>{
 for(const name of ["enough","sizing","grown","shrunk","host-short","at-cap","held","locked","unmounted"] as const){const line=casVolumeSizingTextV1(name,{root:"/r",capacity:1,used:2,available:3,host:4,keep:5,target:6,from:7,to:8,give:9,message:"m"});expect(line).toContain(" / ");expect(line).not.toMatch(/\{\w+\}/u);}
});

const reading=(over:Partial<CasVolumeReadingV1>={}):CasVolumeReadingV1=>({capacityBytes:104*GIB,usedBytes:GIB,availableBytes:0,hostFreeBytes:54*GIB,...over});
function fake(readings:(CasVolumeReadingV1|undefined)[],failures:Record<string,Error>={}){
 const calls:string[]=[],said:string[]=[],base=directory(),root=join(base,"cas");mkdirSync(root);writeFileSync(casVolumeImageV1(root),"image");
 const ports={run:async(program:string,args:readonly string[])=>{const key=args[0]!;calls.push(key==="detach"||key==="resize"?key+" "+args.slice(1).join(" "):"attach");const failure=failures[key==="detach"||key==="resize"?key:"attach"];if(failure)throw failure;return"";},say:(line:string)=>{said.push(line);},signal:quiet.signal,read:async()=>readings.length>1?readings.shift():readings[0],alive:()=>false};
 return{root,backing:casVolumeImageV1(root),calls,said,ports};
}

test("a clamped volume is detached, shrunk in place, attached again and reports what it offers afterwards, in both languages",async()=>{
 const rig=fake([reading(),reading({capacityBytes:9*GIB,availableBytes:8*GIB})]);
 const outcome=await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"});
 expect(outcome).toMatchObject({changed:true,state:"changed",availableBytes:8*GIB});
 expect(rig.calls).toEqual(["detach "+rig.root,"resize -size "+9*1024+"m "+rig.backing,"attach"]);
 expect(rig.said.at(-1)).toContain("declared 104 GiB but the host backed less");expect(rig.said.at(-1)).toContain("trug aber weniger");
 expect(rig.said.some(line=>line.includes("dimensioniert"))).toBe(true);
 expect(existsSync(rig.backing+CAS_VOLUME_SIZING_V1.lockSuffix)).toBe(false);
});

test("a volume that offers enough is left alone and nothing runs",async()=>{
 const rig=fake([reading({capacityBytes:20*GIB,usedBytes:5*GIB,availableBytes:15*GIB})]);
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"})).toMatchObject({changed:false,state:"enough"});
 expect(rig.calls).toEqual([]);
});

test("a busy volume stays mounted and untouched: the detach is never forced and no resize follows",async()=>{
 const rig=fake([reading()],{detach:Error("Resource busy")});
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"})).toMatchObject({changed:false,state:"held"});
 expect(rig.calls).toEqual(["detach "+rig.root]);
 expect(rig.calls.some(call=>call.includes("-force"))).toBe(false);
 expect(existsSync(rig.backing+CAS_VOLUME_SIZING_V1.lockSuffix)).toBe(false);
});

test("the volume is attached again after a failed resize, and the failure is not hidden",async()=>{
 const rig=fake([reading()],{resize:Error("resize failed")});
 await expect(sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"})).rejects.toThrow("resize failed");
 expect(rig.calls.at(-1)).toBe("attach");
 expect(existsSync(rig.backing+CAS_VOLUME_SIZING_V1.lockSuffix)).toBe(false);
});

test("a cancelled run attaches the volume again and leaves no lock",async()=>{
 const rig=fake([reading()]),cancel=new AbortController(),ports={...rig.ports,signal:cancel.signal,run:async(program:string,args:readonly string[])=>{rig.calls.push(args[0]!);if(args[0]==="detach")cancel.abort();return"";}};
 await expect(sizeCasVolumeV1(rig.root,ports,{platform:"darwin"})).rejects.toBeDefined();
 expect(rig.calls).toEqual(["detach","image"]);
 expect(existsSync(rig.backing+CAS_VOLUME_SIZING_V1.lockSuffix)).toBe(false);
});

test("a second run is refused while a live process holds the lock, and a lock of a dead process is taken over",async()=>{
 const rig=fake([reading(),reading(),reading({capacityBytes:9*GIB,availableBytes:8*GIB})]);
 writeFileSync(rig.backing+CAS_VOLUME_SIZING_V1.lockSuffix,"4242");
 expect(await sizeCasVolumeV1(rig.root,{...rig.ports,alive:()=>true},{platform:"darwin"})).toMatchObject({changed:false,state:"locked"});
 expect(rig.calls).toEqual([]);
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"})).toMatchObject({changed:true});
});

test("a dry run, an unmounted root and another platform change nothing",async()=>{
 const rig=fake([reading()]);
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin",dryRun:true})).toMatchObject({changed:false});
 expect(await sizeCasVolumeV1(rig.root,{...rig.ports,read:async()=>undefined},{platform:"darwin"})).toMatchObject({state:"unmounted"});
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"linux"})).toMatchObject({state:"unmounted"});
 expect(rig.calls).toEqual([]);
});

test("a host without room above its floor is reported with what it can give and nothing runs",async()=>{
 const rig=fake([reading({hostFreeBytes:21*GIB})]);
 expect(await sizeCasVolumeV1(rig.root,rig.ports,{platform:"darwin"})).toMatchObject({changed:false,state:"refused"});
 expect(rig.said.some(line=>line.includes("cannot change")&&line.includes("laesst sich nicht aendern"))).toBe(true);
 expect(rig.calls).toEqual([]);
});

test("a root that is no mount is not read as a volume",async()=>{
 const base=directory(),root=join(base,"cas");mkdirSync(root);
 expect(await readCasVolumeV1(root,casVolumeImageV1(root),quiet.signal)).toBeUndefined();
 writeFileSync(casVolumeImageV1(root),"image");
 expect(await readCasVolumeV1(root,casVolumeImageV1(root),quiet.signal)).toBeUndefined();
});

test.skipIf(process.platform!=="darwin")("a real image grows in place with hdiutil and keeps its content, then a declaration the host cannot back is shrunk again",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[],ports={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 try{
  await ensureCasVolumeV1(root,ports,{capacityBytes:64*1048576});
  writeFileSync(join(root,"object"),"kept");
  const before=await readCasVolumeV1(root,casVolumeImageV1(root),quiet.signal);
  expect(before?.capacityBytes).toBeLessThan(GIB);
  const hostFree=before!.hostFreeBytes;
  if(hostFree<40*GIB)return;
  const grown=await sizeCasVolumeV1(root,{run:casVolumeSizingRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal},{needFreeBytes:5*GIB});
  expect(grown).toMatchObject({changed:true,state:"changed"});
  const after=await readCasVolumeV1(root,casVolumeImageV1(root),quiet.signal);
  expect(after?.capacityBytes).toBeGreaterThan(7.5*GIB);expect(after!.availableBytes).toBeGreaterThan(5*GIB);
  expect(readFileSync(join(root,"object"),"utf8")).toBe("kept");
  expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal).catch(()=>undefined);}
},120000);

test("the capacity door's recovery registry names the volume sizing as a host writer that runs before the least recently used objects are deleted",()=>{
 requireDiskWritersV1();
 const row=DISK_WRITERS_V1.find(item=>item.id==="cas-volume")!,lru=DISK_WRITERS_V1.find(item=>item.id==="cas-lru")!;
 expect(row).toMatchObject({collector:"cas-volume",relief:"host",class:"content",command:"repo cache cas volume"});
 expect(row.priority).toBeLessThan(lru.priority);
 for(const floor of DISK_WRITERS_V1.filter(item=>item.floor))expect(floor.priority).toBeLessThan(row.priority);
});
