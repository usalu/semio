import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{join}from"node:path";
import fixture from"./🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import imageSchema from"../../../🧬️schema/🔣️.json"with{type:"json"};
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{nativeImageAttachArgumentsV1,nativeImageAttachProgramV1}from"../../👤️owners/🟦️.ts";
import{applyNativeImageVolumeSilenceV1,createNativeImageVolumeSilenceSeedV1,decideNativeImageVolumeSilenceV1,hasNativeImageVolumeSilenceMarkerV1,nativeImageSeededCreateArgumentsV1,nativeImageVolumeSilencedV1,observeNativeImageVolumeSilenceV1,type NativeImageVolumeSilenceFactsV1}from"../🟦️.ts";
const protocol=schema.definitions.Protocol.const,hex=(index:number)=>index.toString(16).padStart(16,"0");
const run=(program:string,args:readonly string[])=>{const result=spawnSync(program,[...args],{encoding:"utf8",env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}});return{status:result.status,stdout:result.stdout,stderr:result.stderr};};
const oracle=(directory:string)=>JSON.parse(run("/usr/bin/python3",["-I","-c","import os,sys,re,json\np=re.compile(sys.argv[2])\nr=[e.stat(follow_symlinks=False).st_size for e in os.scandir(sys.argv[1]) if e.is_file(follow_symlinks=False) and p.fullmatch(e.name)]\nprint(json.dumps({'files':len(r),'bytes':sum(r)}))",directory,protocol.logPattern]).stdout)as{files:number;bytes:number};
const owner=(path:string)=>Number(run("/usr/bin/python3",["-I","-c","import os,sys;print(os.lstat(sys.argv[1]).st_uid)",path]).stdout);
const logs=(root:string,count:number,size=1000)=>{const directory=join(root,protocol.serviceDirectory);mkdirSync(directory,{recursive:true});for(let index=0;index<count;index++)writeFileSync(join(directory,hex(index+1)),"x".repeat(size));};
const settle=async(path:string)=>{for(let attempt=0;attempt<20&&!existsSync(path);attempt++)await new Promise(resolve=>setTimeout(resolve,250));return existsSync(path);};
const scratchRoot=()=>realpathSync(mkdtempSync(join(testScratchRootV1("silence"),"silence-")));
test("observation tolerates a discovered log disappearing and retains cancellation",async()=>{
 const root=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"silence-"))),row=fixture.observationRace,directory=join(root,protocol.serviceDirectory);
 try{
  logs(root,row.logs,row.bytesPerLog);let checks=0;
  const facts=observeNativeImageVolumeSilenceV1(root,()=>{if(++checks===1)rmSync(join(directory,hex(row.removed)));});
  const {default:glob}=await import("fast-glob"),names=glob.sync("*",{cwd:directory,onlyFiles:true,followSymbolicLinks:false}).filter(name=>new RegExp(protocol.logPattern,"u").test(name));
  const census={files:names.length,bytes:names.reduce((sum,name)=>sum+lstatSync(join(directory,name)).size,0)};
  expect(census).toEqual({files:row.files,bytes:row.bytes});expect({files:facts.logFiles,bytes:facts.logBytes}).toEqual(census);
  writeFileSync(join(directory,hex(row.removed)),"x".repeat(row.bytesPerLog));
  const cancelled=Object.assign(Error("cancelled observation"),{code:"ENOENT"});
  let interruption:unknown;try{observeNativeImageVolumeSilenceV1(root,()=>{throw cancelled;});}catch(error){interruption=error;}
  expect(interruption).toBe(cancelled);
  for(const mutation of row.directoryMutations){
   const changed=join(root,mutation),service=join(changed,protocol.serviceDirectory);mkdirSync(changed);logs(changed,row.logs,row.bytesPerLog);let applied=false,refusal:unknown;
   try{observeNativeImageVolumeSilenceV1(changed,()=>{if(applied)return;applied=true;if(mutation==="remove")rmSync(service,{recursive:true});else{renameSync(service,join(changed,"original"));mkdirSync(service);}});}catch(error){refusal=error;}
   expect(applied).toBe(true);expect((refusal as NodeJS.ErrnoException)?.code).toBe("ENOENT");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the silence corpus is schema-valid and every decision is reproduced",()=>{
 expect(validateJsonSchemaSubset(schema.definitions.Corpus,fixture,schema)).toEqual([]);
 for(const row of fixture.cases){const decision=decideNativeImageVolumeSilenceV1(row.facts as NativeImageVolumeSilenceFactsV1,row.phase as "attach"|"open");expect({name:row.name,actions:[...decision.actions],refusal:decision.refusal}as unknown).toEqual({name:row.name,actions:row.actions,refusal:row.refusal});}
});
test.skipIf(process.platform==="win32"||process.getuid?.()===0)("inaccessible service metadata refuses without assuming an empty log",async()=>{
 const root=scratchRoot(),directory=join(root,protocol.serviceDirectory);
 try{
  logs(root,1);writeFileSync(join(directory,protocol.serviceMarker),"");writeFileSync(join(root,protocol.spotlightMarker),"");chmodSync(directory,0);
  const facts=observeNativeImageVolumeSilenceV1(root);
  expect(decideNativeImageVolumeSilenceV1(facts,"open").refusal).toBe("foreign-service-directory");
  await expect(applyNativeImageVolumeSilenceV1(root,"open",{check:()=>{}})).rejects.toThrow("hdiutil detach");
 }finally{chmodSync(directory,0o700);rmSync(root,{recursive:true,force:true});}
});
test("seeded creation arguments are closed and the seed carries both markers",()=>{
 const seed=createNativeImageVolumeSilenceSeedV1();
 try{
  expect(nativeImageSeededCreateArgumentsV1(66060288,"/x/fixed.dmg",seed.directory)).toEqual(["create","-size","63m","-format","UDRW","-nospotlight","-fs",imageSchema.definitions.ImageProtocol.const.filesystem,"-volname","semio","-srcfolder",seed.directory,"/x/fixed.dmg"]);
  expect(()=>nativeImageSeededCreateArgumentsV1(66060289,"/x",seed.directory)).toThrow("Unit-aligned");
  expect(readdirSync(seed.directory).sort()).toEqual([protocol.spotlightMarker,protocol.serviceDirectory].sort());
  expect(readdirSync(join(seed.directory,protocol.serviceDirectory))).toEqual([protocol.serviceMarker]);
  expect(lstatSync(join(seed.directory,protocol.serviceDirectory)).mode&0o777).toBe(protocol.serviceDirectoryMode);
  expect(nativeImageVolumeSilencedV1(seed.directory,"attach")).toBe(true);
 }finally{seed.dispose();}
 expect(existsSync(seed.directory)).toBe(false);
});
test("observation agrees with an independent census and the policy prunes 400 logs in cancellable batches",async()=>{
 const root=scratchRoot();
 try{
  logs(root,400,1000);writeFileSync(join(root,protocol.serviceDirectory,protocol.uuidFile),"UUID");writeFileSync(join(root,protocol.serviceDirectory,"stray"),"x");
  const facts=observeNativeImageVolumeSilenceV1(root),census=oracle(join(root,protocol.serviceDirectory));
  expect({files:facts.logFiles,bytes:facts.logBytes}).toEqual(census);expect(census.files).toBe(400);
  expect(facts.marker).toBe("absent");expect(nativeImageVolumeSilencedV1(root,"open")).toBe(false);
  const progress:number[][]=[];let checks=0;
  await expect(applyNativeImageVolumeSilenceV1(root,"attach",{check:()=>{if(progress.length>=2)throw Error("cancelled");checks++;},progress:(done,total)=>progress.push([done,total])})).rejects.toThrow("cancelled");
  const partial=oracle(join(root,protocol.serviceDirectory));expect(partial.files).toBeLessThan(400);expect(partial.files).toBeGreaterThan(0);
  const done=await applyNativeImageVolumeSilenceV1(root,"attach",{check:()=>{}});
  expect(done.logFiles).toBe(0);expect(oracle(join(root,protocol.serviceDirectory))).toEqual({files:0,bytes:0});
  expect(existsSync(join(root,protocol.serviceDirectory,protocol.serviceMarker))).toBe(true);expect(existsSync(join(root,protocol.spotlightMarker))).toBe(true);
  expect(existsSync(join(root,protocol.serviceDirectory,protocol.uuidFile))).toBe(true);expect(existsSync(join(root,protocol.serviceDirectory,"stray"))).toBe(true);
  expect(progress.slice(0,2)).toEqual([[64,400],[128,400]]);expect(checks).toBeGreaterThan(0);
  expect(hasNativeImageVolumeSilenceMarkerV1(root)).toBe(true);expect(nativeImageVolumeSilencedV1(root,"attach")).toBe(true);
  await applyNativeImageVolumeSilenceV1(root,"attach",{check:()=>{}});
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a link as service directory and a service directory the user cannot write are refused with the remedy",async()=>{
 const root=scratchRoot(),linked=scratchRoot();
 try{
  symlinkSync(linked,join(root,protocol.serviceDirectory));
  await expect(applyNativeImageVolumeSilenceV1(root,"attach",{check:()=>{}})).rejects.toThrow("must be a real directory");
  if(process.getuid?.()!==0){
   rmSync(join(root,protocol.serviceDirectory));logs(linked,3);chmodSync(join(linked,protocol.serviceDirectory),0o500);
   await expect(applyNativeImageVolumeSilenceV1(linked,"attach",{check:()=>{}})).rejects.toThrow("hdiutil detach");
   expect(oracle(join(linked,protocol.serviceDirectory)).files).toBe(3);
  }
 }finally{try{chmodSync(join(linked,protocol.serviceDirectory),0o700);}catch{}rmSync(root,{recursive:true,force:true});rmSync(linked,{recursive:true,force:true});}
});
test.skipIf(process.platform!=="darwin")("a seeded image attached with production arguments is user-owned, silenced, unindexed and the same format as the unseeded type",async()=>{
 const scratch=scratchRoot(),attached:string[]=[],seed=createNativeImageVolumeSilenceSeedV1(),protocolImage=imageSchema.definitions.ImageProtocol.const;
 try{
  const mount=join(scratch,"m"),image=join(scratch,"seeded.dmg"),plain=join(scratch,"plain.dmg");mkdirSync(mount);
  expect(run("/usr/bin/hdiutil",nativeImageSeededCreateArgumentsV1(32*1048576,image,seed.directory)).status).toBe(0);
  expect(run("/usr/bin/hdiutil",["create","-size","32m","-type",protocolImage.format,"-nospotlight","-fs",protocolImage.filesystem,"-volname","semio",plain]).status).toBe(0);
  const format=(path:string)=>run("/usr/bin/python3",["-I","-c","import plistlib,subprocess,sys\nprint(plistlib.loads(subprocess.run(['/usr/bin/hdiutil','imageinfo','-plist',sys.argv[1]],capture_output=True).stdout)['Format'])",path]).stdout.trim();
  expect(format(image)).toBe(format(plain));expect(lstatSync(image).size).toBe(lstatSync(plain).size);
  expect(run(nativeImageAttachProgramV1,nativeImageAttachArgumentsV1(mount,image)).status).toBe(0);attached.push(mount);
  expect(await settle(join(mount,protocol.serviceDirectory))).toBe(true);
  expect(owner(join(mount,protocol.serviceDirectory))).toBe(process.getuid!());expect(owner(join(mount,protocol.serviceDirectory,protocol.serviceMarker))).toBe(process.getuid!());
  expect(nativeImageVolumeSilencedV1(mount,"attach")).toBe(true);
  await new Promise(resolve=>setTimeout(resolve,2000));
  expect(run("/usr/bin/mdutil",["-s",mount]).stdout).not.toContain("Indexing enabled");
  expect(existsSync(join(mount,".Spotlight-V100"))).toBe(false);
  const facts=await applyNativeImageVolumeSilenceV1(mount,"attach",{check:()=>{}});expect(facts.logFiles).toBe(0);
 }finally{for(const mount of attached.reverse())run("/usr/bin/hdiutil",["detach","-force",mount]);seed.dispose();rmSync(scratch,{recursive:true,force:true});}
},120000);
test.skipIf(process.platform!=="darwin")("a legacy image with an accumulated log directory is repaired at attach and a root-owned service directory is refused",async()=>{
 const scratch=scratchRoot(),attached:string[]=[],protocolImage=imageSchema.definitions.ImageProtocol.const;
 try{
  const legacy=join(scratch,"legacy.dmg"),mine=join(scratch,"mine"),theirs=join(scratch,"theirs");mkdirSync(mine);mkdirSync(theirs);
  expect(run("/usr/bin/hdiutil",["create","-size","32m","-type",protocolImage.format,"-nospotlight","-fs",protocolImage.filesystem,"-volname","semio",legacy]).status).toBe(0);
  expect(run("/usr/bin/hdiutil",["attach","-nobrowse","-noautoopen","-owners","on","-mountpoint",theirs,legacy]).status).toBe(0);attached.push(theirs);
  if(await settle(join(theirs,protocol.serviceDirectory))&&owner(join(theirs,protocol.serviceDirectory))!==process.getuid!()){
   await expect(applyNativeImageVolumeSilenceV1(theirs,"attach",{check:()=>{}})).rejects.toThrow("hdiutil detach");
   expect(existsSync(join(theirs,protocol.serviceDirectory,protocol.serviceMarker))).toBe(false);
  }
  run("/usr/bin/hdiutil",["detach","-force",theirs]);attached.pop();
  expect(run("/usr/bin/hdiutil",["attach","-nobrowse","-noautoopen","-owners","off","-mountpoint",mine,legacy]).status).toBe(0);attached.push(mine);
  await settle(join(mine,protocol.serviceDirectory));logs(mine,250,2000);
  const before=oracle(join(mine,protocol.serviceDirectory));expect(before.files).toBeGreaterThanOrEqual(250);expect(before.files).toBeLessThan(266);
  expect(nativeImageVolumeSilencedV1(mine,"open")).toBe(false);
  const facts=await applyNativeImageVolumeSilenceV1(mine,"attach",{check:()=>{}});
  expect(facts.logFiles).toBe(0);expect(oracle(join(mine,protocol.serviceDirectory)).files).toBe(0);
  expect(existsSync(join(mine,protocol.serviceDirectory,protocol.serviceMarker))).toBe(true);expect(nativeImageVolumeSilencedV1(mine,"open")).toBe(true);
 }finally{for(const mount of attached.reverse())run("/usr/bin/hdiutil",["detach","-force",mount]);rmSync(scratch,{recursive:true,force:true});}
},120000);

test("observation derives writability from mode bits and never calls the access system call",()=>{
 const root=scratchRoot(),directory=join(root,protocol.serviceDirectory);
 try{
  mkdirSync(directory,{mode:0o700});chmodSync(directory,0o700);
  const owned=process.getuid?.()===0||observeNativeImageVolumeSilenceV1(root).writable;expect(owned).toBe(true);
  chmodSync(directory,0o500);const refused=process.getuid?.()===0||!observeNativeImageVolumeSilenceV1(root).writable;expect(refused).toBe(true);
  const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");expect(source).not.toMatch(/\baccess(?:Sync)?\s*\(/u);expect(source).not.toContain("constants.R_OK");
 }finally{try{chmodSync(directory,0o700);}catch{}rmSync(root,{recursive:true,force:true});}
});
import{ensureNativeImageVolumeMarkersV1}from"../🟦️.ts";
test("the declared markers are created at a volume root, idempotently, and an independent reader sees the same tree",()=>{
 const root=scratchRoot();
 try{
  expect(protocol.markers).toEqual([".fseventsd/no_log",".metadata_never_index"]);
  const first=ensureNativeImageVolumeMarkersV1(root);
  expect({created:[...first.created],present:[...first.present],failed:[...first.failed]}).toEqual({created:[...protocol.markers],present:[],failed:[]});
  const second=ensureNativeImageVolumeMarkersV1(root);
  expect({created:[...second.created],present:[...second.present],failed:[...second.failed]}).toEqual({created:[],present:[...protocol.markers],failed:[]});
  const seen=JSON.parse(run("/usr/bin/python3",["-I","-c","import os,sys,json\nr=sys.argv[1]\nout=[]\nfor m in json.loads(sys.argv[2]):\n  p=os.path.join(r,m)\n  st=os.lstat(p)\n  out.append([m,os.path.isfile(p) and not os.path.islink(p),st.st_size])\nprint(json.dumps(out))",root,JSON.stringify(protocol.markers)]).stdout);
  expect(seen).toEqual(protocol.markers.map(marker=>[marker,true,0]));
  expect(lstatSync(join(root,protocol.serviceDirectory)).isDirectory()).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the markers never fail the caller: a missing root, a link in place of the service directory and a directory in place of a marker are reported by code",()=>{
 const root=scratchRoot();
 try{
  expect(ensureNativeImageVolumeMarkersV1(join(root,"absent")).failed.map(row=>row.code)).toEqual(["ENOENT"]);
  const linked=join(root,"linked");mkdirSync(linked);symlinkSync(root,join(linked,protocol.serviceDirectory));
  const linkedResult=ensureNativeImageVolumeMarkersV1(linked);
  expect(linkedResult.failed.map(row=>row.path)).toEqual([protocol.markers[0]]);expect(linkedResult.created).toEqual([protocol.markers[1]]);
  const blocked=join(root,"blocked");mkdirSync(join(blocked,protocol.spotlightMarker),{recursive:true});
  const blockedResult=ensureNativeImageVolumeMarkersV1(blocked);
  expect(blockedResult.failed).toEqual([{path:protocol.spotlightMarker,code:"EEXIST"}]);expect(blockedResult.created).toEqual([protocol.markers[0]]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
