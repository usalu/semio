import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casMeasuredPathV1,measureCasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {nativeImageShardCapBytesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {CAS_VOLUME_PROTOCOL_V1,casVolumeImageV1,casVolumePlanV1,casVolumeTextV1,ensureCasVolumeV1,observeCasVolumeV1,type CasVolumeFactsV1} from "../🟦️.ts";

const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {facts:CasVolumeFactsV1[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {plans:[string,string[],string|null][]};
const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"cas-volume-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const quiet=new AbortController();

test("the independent oracle ran and answered every fact combination",()=>{expect(run.status).toBe(0);expect(oracle.plans.length).toBe(fixture.facts.length);expect(fixture.facts.length).toBe(60);});

test("the plan of every fact combination equals the independent oracle",()=>{
 fixture.facts.forEach((facts,index)=>{const plan=casVolumePlanV1(facts);const answer:unknown[]=[plan.outcome,[...plan.actions],plan.refusal];expect(answer,JSON.stringify(facts)).toEqual(oracle.plans[index]!);});
});

test("a legacy store is removed only when the operator asks, and other platforms never change",()=>{
 const base={platform:"darwin",image:"absent",root:"populated"} as const;
 expect(casVolumePlanV1({...base,reset:false}).refusal).toBe("legacy-store");
 expect(casVolumePlanV1({...base,reset:true}).actions).toEqual(["remove-root","create-image","attach"]);
 for(const platform of ["other"] as const)for(const root of ["absent","empty","populated","mounted","other"] as const)expect(casVolumePlanV1({platform,image:"absent",root,reset:true}).outcome).toBe("native");
});

test("the observation reads an absent, an empty, a populated and a foreign directory without touching it",()=>{
 const base=directory(),root=join(base,"cas"),backing=casVolumeImageV1(root);
 expect(observeCasVolumeV1(root,backing,false,"darwin")).toEqual({platform:"darwin",image:"absent",root:"absent",reset:false});
 mkdirSync(root);expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("empty");
 writeFileSync(join(root,"stray"),"x");expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("other");
 rmSync(join(root,"stray"));mkdirSync(join(root,CAS_VOLUME_PROTOCOL_V1.marker));expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("populated");
 writeFileSync(backing,"image");expect(observeCasVolumeV1(root,backing,true,"linux")).toEqual({platform:"other",image:"file",root:"populated",reset:true});
});

test("a refused plan says why in both languages and runs nothing",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[],commands:string[]=[];
 mkdirSync(join(root,"v1"),{recursive:true});
 const plan=await ensureCasVolumeV1(root,{run:async program=>{commands.push(program);},say:line=>lines.push(line),signal:quiet.signal},{platform:"darwin"});
 expect(plan.refusal).toBe("legacy-store");expect(commands).toEqual([]);expect(existsSync(join(root,"v1"))).toBe(true);
 expect(lines[0]).toBe(casVolumeTextV1("legacy-store",{root,image:casVolumeImageV1(root)}));expect(lines[0]).toContain(" / ");
});

test("on another platform nothing runs and the plain directory stays",async()=>{
 const base=directory(),root=join(base,"cas"),commands:string[]=[];
 const plan=await ensureCasVolumeV1(root,{run:async program=>{commands.push(program);},say:()=>undefined,signal:quiet.signal},{platform:"linux"});
 expect(plan.outcome).toBe("native");expect(commands).toEqual([]);expect(existsSync(root)).toBe(false);
});

test.skipIf(process.platform!=="darwin")("on macOS a real volume is created, carries the silence markers from its first mount, serves writes and detaches",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[];
 const {casVolumeRunV1}=await import("../🟦️.ts");
 const real={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 try{
  const plan=await ensureCasVolumeV1(root,real,{capacityBytes:64*1048576});
  expect(plan.actions).toEqual(["create-image","attach"]);
  expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);expect(existsSync(join(root,".metadata_never_index"))).toBe(true);
  writeFileSync(join(root,"probe"),"object");expect(readFileSync(join(root,"probe"),"utf8")).toBe("object");
  expect((await ensureCasVolumeV1(root,real)).outcome).toBe("ready");
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal).catch(()=>undefined);}
});

test("the limit of a store root that has a volume image is the partition of the image, otherwise of the root",()=>{
 const base=directory(),root=join(base,"cas");mkdirSync(root);
 expect(casMeasuredPathV1(root)).toBe(root);
 writeFileSync(casVolumeImageV1(root),"image");
 expect(casMeasuredPathV1(root)).toBe(casVolumeImageV1(root));
 expect(measureCasPartitionV1(root)?.totalBytes).toBe(measureCasPartitionV1(base)?.totalBytes);
});

test("a volume that is already mounted gets its event log switched off again, and a log that cannot be switched off is reported in both languages instead of hidden",async()=>{
 const said:string[]=[],ports={run:async()=>{throw Error("nothing may run");},say:(line:string)=>{said.push(line);},signal:quiet.signal},facts:CasVolumeFactsV1={platform:"darwin",image:"file",root:"mounted",reset:false};
 const calls:string[]=[];
 expect((await ensureCasVolumeV1("/r/cas",ports,{facts,silence:async root=>{calls.push(root);}})).outcome).toBe("ready");
 expect(calls).toEqual(["/r/cas"]);expect(said.at(-1)).toContain("without an event log");
 said.length=0;
 await ensureCasVolumeV1("/r/cas",ports,{facts,silence:async()=>{throw Error("owned by root");}});
 expect(said.some(line=>line.includes("owned by root")&&line.includes("could not be switched off")&&line.includes("abschalten"))).toBe(true);
 expect(said.at(-1)).toContain("without an event log");
});

test("the store image is the one declared exception to the image cap of disposable cache images, with a bilingual reason",()=>{
 const cap=nativeImageShardCapBytesV1(CAS_VOLUME_PROTOCOL_V1.platform);
 expect(cap).toBe(2**35);
 expect(CAS_VOLUME_PROTOCOL_V1.capacityBytes>cap).toBe(CAS_VOLUME_PROTOCOL_V1.exceedsImageCap);
 expect(CAS_VOLUME_PROTOCOL_V1.exceedsImageCapReason.en.length).toBeGreaterThan(40);expect(CAS_VOLUME_PROTOCOL_V1.exceedsImageCapReason.de.length).toBeGreaterThan(40);
});
