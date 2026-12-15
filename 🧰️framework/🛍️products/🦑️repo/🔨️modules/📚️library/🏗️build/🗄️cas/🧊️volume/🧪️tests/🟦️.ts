import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {detachTestMountV1} from "../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statfsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../../🔣️policy.json" with {type:"json"};
import {casMeasuredPathV1,measureCasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {nativeImageShardCapBytesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {redirectCapturedBuiltinReadsV1} from "../../../📥️source/🔏️closure/🍞️bun/🟦️.ts";
import {closureRefusalV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import {CAS_VOLUME_PROTOCOL_V1,casVolumeImageV1,casVolumePlanV1,casVolumeTextV1,casVolumeInventoryV1,ensureCasVolumeV1,casVolumeCreateArgumentsV1,healCasVolumeV1,observeCasVolumeV1,type CasVolumeFactsV1} from "../🟦️.ts";

const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {facts:CasVolumeFactsV1[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {plans:[string,string[],string|null][]};
const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"cas-volume-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const quiet=new AbortController();

test("the independent oracle ran and answered every fact combination",()=>{expect(run.status).toBe(0);expect(oracle.plans.length).toBe(fixture.facts.length);expect(fixture.facts.length).toBe(120);});

test("the plan of every fact combination equals the independent oracle",()=>{
 fixture.facts.forEach((facts,index)=>{const plan=casVolumePlanV1(facts);const answer:unknown[]=[plan.outcome,[...plan.actions],plan.refusal];expect(answer,JSON.stringify(facts)).toEqual(oracle.plans[index]!);});
});

test("a plain directory where the volume belongs is removed when empty and moved aside when it has content, and other platforms never change",()=>{
 const base={platform:"darwin",image:"absent",legacy:"absent",root:"populated"} as const;
 expect(casVolumePlanV1({...base,reset:false}).actions).toEqual(["quarantine-root","create-image","attach"]);
 expect(casVolumePlanV1({...base,reset:true}).actions).toEqual(["quarantine-root","create-image","attach"]);expect(casVolumePlanV1({...base,root:"empty",reset:false}).actions).toEqual(["remove-root","create-image","attach"]);
 for(const platform of ["other"] as const)for(const root of ["absent","empty","populated","mounted","other"] as const)expect(casVolumePlanV1({platform,image:"absent",legacy:"file",root,reset:true}).outcome).toBe("native");
});

test("the observation reads an absent, an empty, a populated and a foreign directory without touching it",()=>{
 const base=directory(),root=join(base,"cas"),backing=casVolumeImageV1(root);
 expect(observeCasVolumeV1(root,backing,false,"darwin")).toEqual({platform:"darwin",image:"absent",legacy:"absent",root:"absent",reset:false});
 mkdirSync(root);expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("empty");
 writeFileSync(join(root,"stray"),"x");expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("other");
 rmSync(join(root,"stray"));mkdirSync(join(root,CAS_VOLUME_PROTOCOL_V1.marker));expect(observeCasVolumeV1(root,backing,false,"darwin").root).toBe("populated");
 mkdirSync(backing);expect(observeCasVolumeV1(root,backing,false,"darwin").image).toBe("other");writeFileSync(join(backing,"Info.plist"),"x");writeFileSync(root+".dmg","old");
 expect(observeCasVolumeV1(root,backing,true,"linux")).toEqual({platform:"other",image:"bundle",legacy:"file",root:"populated",reset:true});
});

test("an empty plain directory is removed, one with content is never deleted but moved aside once with an en/de warning, and attach proceeds",async()=>{
 const ports=(lines:string[])=>({run:async()=>{},say:(line:string)=>{lines.push(line);},signal:quiet.signal}),opts={platform:"darwin" as const,capacityBytes:64*1048576,silence:async()=>undefined,mountedOf:()=>false};
 const empty=directory(),emptyRoot=join(empty,"cas");mkdirSync(emptyRoot);
 const emptyLines:string[]=[];await ensureCasVolumeV1(emptyRoot,ports(emptyLines),opts).catch(()=>undefined);
 expect(readdirSync(empty).filter(name=>name.startsWith("cas.unexpected-"))).toEqual([]);expect(emptyLines.some(line=>line.includes("moved aside"))).toBe(false);
 const full=directory(),root=join(full,"cas"),lines:string[]=[];
 mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","object"),"x");
 const plan=await ensureCasVolumeV1(root,ports(lines),opts).catch(()=>undefined);
 expect(plan===undefined||plan.actions[0]==="quarantine-root").toBe(true);
 const aside=readdirSync(full).filter(name=>name.startsWith("cas"+CAS_VOLUME_PROTOCOL_V1.unexpectedInfix));
 expect(aside.length).toBe(1);expect(readFileSync(join(full,aside[0]!,"v1","object"),"utf8")).toBe("x");
 expect(lines[0]).toContain(" / ");expect(lines[0]).toContain(aside[0]!);expect(lines[0]).toMatch(/moved aside.* \/ .*verschoben/u);
});

test("a path that became a mount point between the check and the removal is neither removed nor moved aside",async()=>{
 for(const populated of [false,true]){
  const base=directory(),root=join(base,"cas");mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","object"),"live");if(!populated)rmSync(join(root,"v1"),{recursive:true});
  const lines:string[]=[];
  await ensureCasVolumeV1(root,{run:async()=>{},say:line=>{lines.push(line);},signal:quiet.signal},{platform:"darwin",capacityBytes:64*1048576,silence:async()=>undefined,mountedOf:()=>true}).catch(()=>undefined);
  expect(existsSync(root),String(populated)).toBe(true);expect(readdirSync(base).filter(name=>name.startsWith("cas.unexpected-"))).toEqual([]);
  if(populated)expect(readFileSync(join(root,"v1","object"),"utf8")).toBe("live");
 }
});

test("on another platform nothing runs and the plain directory stays",async()=>{
 const base=directory(),root=join(base,"cas"),commands:string[]=[];
 const plan=await ensureCasVolumeV1(root,{run:async program=>{commands.push(program);},say:()=>undefined,signal:quiet.signal},{platform:"linux"});
 expect(plan.outcome).toBe("native");expect(commands).toEqual([]);expect(existsSync(root)).toBe(false);
});

test("the elastic volume is declared at the policy maximum",()=>{
 expect(casVolumeCreateArgumentsV1("/i","/s").slice(0,3)).toEqual(["create","-size",String(CAS_VOLUME_PROTOCOL_V1.capacityBytes/1048576)+"m"]);
});

test.skipIf(process.platform!=="darwin")("on macOS a real elastic volume is created at its declared size, occupies almost nothing, carries the silence markers from its first mount, serves writes and detaches",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[];
 const {casVolumeRunV1}=await import("../🟦️.ts");
 const real={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 try{
  const smoke=1073741824,plan=await ensureCasVolumeV1(root,real,{capacityBytes:smoke});
  expect(plan.actions).toEqual(["create-image","attach"]);
  expect(observeCasVolumeV1(root,casVolumeImageV1(root),false).image).toBe("bundle");
  expect(lines.some(line=>line.includes("elastic volume")&&line.includes("elastisch"))).toBe(true);
  expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);expect(existsSync(join(root,".metadata_never_index"))).toBe(true);
  writeFileSync(join(root,"probe"),"object");expect(readFileSync(join(root,"probe"),"utf8")).toBe("object");
  const declared=statfsSync(root);expect(declared.blocks*declared.bsize).toBeGreaterThan(smoke*0.9);
  expect(spawnSync("du",["-sk",casVolumeImageV1(root)],{encoding:"utf8"}).stdout.split("\t")[0]).toSatisfy((kib:string)=>Number(kib)<512*1024);
  expect((await ensureCasVolumeV1(root,real)).outcome).toBe("ready");
 }finally{detachTestMountV1(root);}
},30000);

test.skipIf(process.platform!=="darwin")("on macOS a fixed image of the former layout moves onto the elastic volume once: copied, verified, swapped, the fixed image kept aside and no entry lost",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[],legacy=root+CAS_VOLUME_PROTOCOL_V1.legacyImageSuffix;
 const {casVolumeRunV1}=await import("../🟦️.ts");
 const real={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 try{
  await casVolumeRunV1("/usr/bin/hdiutil",["create","-size","64m","-fs","Case-sensitive APFS","-volname","semio","-type","SPARSE","-layout","NONE",legacy+".tmp"],quiet.signal);
  await casVolumeRunV1("/usr/bin/hdiutil",["convert",legacy+".tmp.sparseimage","-format","UDRW","-o",legacy],quiet.signal);rmSync(legacy+".tmp.sparseimage",{force:true});
  mkdirSync(root);await casVolumeRunV1("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountPoint",root,legacy],quiet.signal);
  const names:string[]=[];
  for(let index=0;index<60;index++){const dir=join(root,"v1","ab",String(index%7));mkdirSync(dir,{recursive:true});const name=join(dir,"entry-"+index);writeFileSync(name,"entry "+index+"x".repeat(index*37));names.push(name.slice(root.length));}
  const before=casVolumeInventoryV1(root);
  expect(observeCasVolumeV1(root,casVolumeImageV1(root),false)).toMatchObject({image:"absent",legacy:"file",root:"mounted"});
  const plan=await ensureCasVolumeV1(root,real,{pause:async()=>undefined});
  expect(plan.actions).toEqual(["stage-image","migrate"]);
  expect(observeCasVolumeV1(root,casVolumeImageV1(root),false)).toMatchObject({image:"bundle",legacy:"absent",root:"mounted"});
  expect(casVolumeInventoryV1(root)).toEqual(before);
  for(const name of names)expect(readFileSync(join(root,name),"utf8")).toStartWith("entry ");
  expect(readdirSync(base).some(name=>name.startsWith("cas.dmg"+CAS_VOLUME_PROTOCOL_V1.quarantineInfix))).toBe(true);
  expect(existsSync(legacy)).toBe(false);expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);
  expect(lines.some(line=>line.includes("elastic volume")&&line.includes("elastische"))).toBe(true);
  expect((await ensureCasVolumeV1(root,real)).outcome).toBe("ready");
 }finally{detachTestMountV1(root);detachTestMountV1(root+".next");}
},120000);

test.skipIf(process.platform!=="darwin")("a reader that holds the fixed volume stops the swap, the copy is kept and nothing is lost",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[],legacy=root+CAS_VOLUME_PROTOCOL_V1.legacyImageSuffix;
 const {casVolumeRunV1}=await import("../🟦️.ts");
 const real={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 const holder=spawnSync("true");expect(holder.status).toBe(0);
 try{
  await casVolumeRunV1("/usr/bin/hdiutil",["create","-size","64m","-fs","Case-sensitive APFS","-volname","semio","-type","SPARSE","-layout","NONE",legacy+".tmp"],quiet.signal);
  await casVolumeRunV1("/usr/bin/hdiutil",["convert",legacy+".tmp.sparseimage","-format","UDRW","-o",legacy],quiet.signal);rmSync(legacy+".tmp.sparseimage",{force:true});
  mkdirSync(root);await casVolumeRunV1("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountPoint",root,legacy],quiet.signal);
  mkdirSync(join(root,"v1"));writeFileSync(join(root,"v1","entry"),"kept");
  const child=Bun.spawn(["sh","-c","cd "+JSON.stringify(root)+" && exec sleep 60"]);
  try{
   await expect(ensureCasVolumeV1(root,real,{pause:async()=>undefined})).rejects.toThrow();
   expect(lines.some(line=>line.includes("still in use")&&line.includes("noch benutzt"))).toBe(true);
   expect(readFileSync(join(root,"v1","entry"),"utf8")).toBe("kept");expect(existsSync(legacy)).toBe(true);
   expect(existsSync(join(root+".migrating.sparsebundle","Info.plist"))).toBe(true);
  }finally{child.kill();await child.exited;}
  const again=await ensureCasVolumeV1(root,real,{pause:async()=>undefined});
  expect(again.actions).toEqual(["stage-image","migrate"]);
  expect(readFileSync(join(root,"v1","entry"),"utf8")).toBe("kept");expect(existsSync(legacy)).toBe(false);
 }finally{detachTestMountV1(root);detachTestMountV1(root+".next");}
},180000);

test("the limit of a store root that has a volume image is the partition of the image, otherwise of the root",()=>{
 const base=directory(),root=join(base,"cas");mkdirSync(root);
 expect(casMeasuredPathV1(root)).toBe(root);
 mkdirSync(casVolumeImageV1(root));
 expect(casMeasuredPathV1(root)).toBe(casVolumeImageV1(root));
 expect(measureCasPartitionV1(root)?.totalBytes).toBe(measureCasPartitionV1(base)?.totalBytes);
});

test("a volume that is already mounted gets its event log switched off again, and a log that cannot be switched off is reported in both languages instead of hidden",async()=>{
 const said:string[]=[],ports={run:async()=>{throw Error("nothing may run");},say:(line:string)=>{said.push(line);},signal:quiet.signal},facts:CasVolumeFactsV1={platform:"darwin",image:"bundle",legacy:"absent",root:"mounted",reset:false};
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

test("the elastic volume is declared at the policy maximum of the cache, which stays the one source of the quota",()=>{
 expect(CAS_VOLUME_PROTOCOL_V1.capacityBytes).toBe(policy.remoteCache.server.sizing.maximumBytes);
});

test("a volume that is not mounted at the store root is attached again, the plain spill is moved aside, and notices come in both languages; a mounted volume and other platforms are left alone",async()=>{
 const base=directory(),root=join(base,"cas"),backing=casVolumeImageV1(root),said:string[]=[],calls:string[]=[];
 mkdirSync(backing,{recursive:true});writeFileSync(join(backing,"Info.plist"),"x");mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","object"),"spill");
 let mounted=false;const ports={run:async(program:string,args:readonly string[])=>{calls.push(args.includes(backing)?"attach":args[0]!);if(args.includes(backing))mounted=true;},say:(line:string)=>{said.push(line);},signal:quiet.signal};
 const options={platform:"darwin" as const,mountedOf:()=>mounted,silence:async()=>undefined};
 expect(await healCasVolumeV1(root,ports,options)).toBe("healed");
 expect(calls.filter(call=>call==="attach").length).toBe(1);
 expect(readdirSync(base).some(name=>name.startsWith("cas.unexpected-")),"content is moved aside, never deleted").toBe(true);
 expect(said.some(line=>/not mounted.* \/ .*nicht eingehaengt/u.test(line))&&said.some(line=>/again.* \/ .*wieder/u.test(line))).toBe(true);
 calls.length=0;expect(await healCasVolumeV1(root,ports,options),"mounted: nothing to do").toBe("mounted");expect(calls).toEqual([]);
 expect(await healCasVolumeV1(root,ports,{...options,platform:"linux"})).toBe("absent");
 mounted=false;const stuck={...ports,run:async()=>undefined};expect(await healCasVolumeV1(root,stuck,options),"an attach that does not mount is reported").toBe("failed");
 expect(await healCasVolumeV1(join(base,"none"),ports,{platform:"darwin",mountedOf:()=>false}),"without an image nothing is attached").toBe("absent");
});

test("the closed compiler builtin-read coverage accepts this module and its compaction sibling in both module modes, so a sealed promotion that imports them passes",()=>{
 const targets=new Map([["node:fs","./.semio-captured-fs"],["fs","./.semio-captured-fs"],["node:fs/promises","./.semio-captured-fs-promises"],["fs/promises","./.semio-captured-fs-promises"],["node:module","./.semio-captured-module"],["module","./.semio-captured-module"]]);
 const parser=new Bun.Transpiler({loader:"js",target:"bun"}),refusal=(code:string,fields:Readonly<Record<string,string>>)=>closureRefusalV1(code as never,fields,{SEMIO_LANGUAGE:"en"});
 for(const file of [join(import.meta.dir,"..","🟦️.ts"),join(import.meta.dir,"..","🗜️compact","🟦️.ts")]){
  const js=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(readFileSync(file,"utf8"));
  for(const commonJs of [false,true])expect(()=>redirectCapturedBuiltinReadsV1(js,commonJs,parser,targets,refusal,file),file).not.toThrow();
 }
});
