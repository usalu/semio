import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,rmdirSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import ts from "typescript";
import cases from "./🔣️replay.json" with {type:"json"};
import refusals from "./🔣️replay-refusal.json" with {type:"json"};
import {readNativeImageCustodyRecordV1} from "../🏷️custody-record/🟦️.ts";
import {capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1} from "./🟦️.ts";

const custody='{"version":1,"custody":"published"}\n';
test.each(cases)("funded physical replay: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="continuePersistentFundedRetirementV1");if(!owner)throw Error("Mounted physical continuation missing");
 const js=ts.transpileModule(owner.getText(source)+";return continuePersistentFundedRetirementV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-replay-")),directory=join(root,"child"),quarantine=directory+".funded-retired";
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));for(const name of ["fixed.dmg","substrate-birth.json","image.json",...row.custody?["custody.json"]:[]])writeFileSync(join(directory,name),name==="custody.json"?custody:name);
  const digest=(name:string)=>createHash("sha256").update(readFileSync(join(directory,name))).digest("hex"),intent={phase:"prepared",request:{directory},claim:null,receiptSha256:digest("image.json"),stageSha256:digest("substrate-birth.json"),roster:capturePersistentFundedRetirementRosterV1(directory)},events:string[]=[];let count=0,armed=row.interrupt>0;
  const effect=(name:string,run:()=>void)=>{run();events.push(name);if(armed&&++count===row.interrupt){armed=false;throw Error("interrupted");}};
  const ports={lstatSync,join,dirname,renameSync:(a:string,b:string)=>effect("rename",()=>renameSync(a,b)),unlinkSync:(p:string)=>effect("unlink",()=>unlinkSync(p)),rmdirSync:(p:string)=>effect("rmdir",()=>rmdirSync(p)),capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1,nativeCreatorClaimAbsentV1:async()=>true,verifyRecoveredNativeCreatorClaimWitnessV1:async()=>{},withNativeStorageSelectionAtV1:(_p:unknown,_s:unknown,run:Function)=>run(),nativeStorageMappedV1:async()=>false,requireNativeInactiveCapsuleReadersV1:async()=>{},requireArtifactDescriptorClosureV1:()=>{},syncNativeCleanupDirectoryV1:async()=>{},syncNativeSiblingParentDirectoryV1:async()=>{},readNativeImageRetirementFileV1:(p:string)=>({bytes:readFileSync(p)}),readNativeImageCustodyRecordV1,createHash,markFundedRetirementIntentAbsentV1:async(v:object)=>({...v,phase:"absent"}),fundedRetirementProtocolV1:{quarantineSuffix:".funded-retired"}};
  const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
  if(row.interrupt)await expect(run(intent,{},()=>{})).rejects.toThrow("interrupted");
  const completed=await run(intent,{},()=>{}),oracle=db.query("select case when ?1=0 and ?2=0 then 'absent' else 'refuse' end phase").get(lstatSync(directory,{throwIfNoEntry:false})?1:0,lstatSync(quarantine,{throwIfNoEntry:false})?1:0) as {phase:string};
  expect(completed.phase).toBe(oracle.phase);expect(completed.phase).toBe("absent");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.each(refusals)("funded physical replay refuses $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="continuePersistentFundedRetirementV1");if(!owner)throw Error("Mounted physical continuation missing");
 const js=ts.transpileModule(owner.getText(source)+";return continuePersistentFundedRetirementV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-refuse-")),directory=join(root,"child"),quarantine=directory+".funded-retired";
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));for(const name of ["fixed.dmg","substrate-birth.json","image.json","custody.json"])writeFileSync(join(directory,name),name==="custody.json"?custody:name);
  const digest=(name:string)=>createHash("sha256").update(readFileSync(join(directory,name))).digest("hex"),roster=capturePersistentFundedRetirementRosterV1(directory),mount=roster.find(entry=>entry.name==="m")!,witness={root:{dev:mount.device,ino:row.reason==="witness"?"999":mount.inode,mode:mount.mode}},intent={phase:"prepared",request:{directory},claim:["claim","witness","witness-check"].includes(row.reason)?witness:null,receiptSha256:digest("image.json"),stageSha256:digest("substrate-birth.json"),roster},events:string[]=[];
  if(row.reason==="foreign")writeFileSync(join(directory,"foreign"),"x");if(row.reason==="identity"){unlinkSync(join(directory,"fixed.dmg"));writeFileSync(join(directory,"fixed.dmg"),"fixed.dmg");}if(row.reason==="receipt")writeFileSync(join(directory,"image.json"),"changed");if(row.reason==="custody")writeFileSync(join(directory,"custody.json"),'{"version":1,"custody":"idle"}\n');
  const ports={lstatSync,join,dirname,renameSync:(a:string,b:string)=>{events.push("rename");renameSync(a,b);},unlinkSync:(p:string)=>{events.push("unlink");unlinkSync(p);},rmdirSync:(p:string)=>{events.push("rmdir");rmdirSync(p);},capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,nativeCreatorClaimAbsentV1:async()=>!["witness","witness-check"].includes(row.reason),verifyRecoveredNativeCreatorClaimWitnessV1:async()=>{if(row.reason==="witness-check")throw Error("witness");},nativeImageMountModeAdmittedV1:(a:number,b:number)=>a===b,withNativeStorageSelectionAtV1:(_p:unknown,_s:unknown,run:Function)=>run(),nativeStorageMappedV1:async()=>row.reason==="mapped",requireNativeInactiveCapsuleReadersV1:async()=>{},requireArtifactDescriptorClosureV1:()=>{},syncNativeCleanupDirectoryV1:async()=>{},syncNativeSiblingParentDirectoryV1:async()=>{},readNativeImageRetirementFileV1:(p:string)=>({bytes:readFileSync(p)}),readNativeImageCustodyRecordV1,createHash,markFundedRetirementIntentAbsentV1:async(v:object)=>({...v,phase:"absent"}),fundedRetirementProtocolV1:{quarantineSuffix:".funded-retired"}};
  const run=new Function(...Object.keys(ports),js)(...Object.values(ports));await expect(run(intent,{},()=>{if(row.reason==="cancel")throw Error("cancel");})).rejects.toThrow();expect(events).toEqual([]);expect(lstatSync(directory,{throwIfNoEntry:false})).toBeDefined();expect(lstatSync(quarantine,{throwIfNoEntry:false})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("replay accepts consistent device rebound only after creator verification",async()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="continuePersistentFundedRetirementV1");if(!owner)throw Error("Mounted physical continuation missing");
 const js=ts.transpileModule(owner.getText(source)+";return continuePersistentFundedRetirementV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-rebound-")),directory=join(root,"child"),events:string[]=[];
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));for(const name of ["fixed.dmg","substrate-birth.json","image.json","custody.json"])writeFileSync(join(directory,name),name==="custody.json"?custody:name);
  const digest=(name:string)=>createHash("sha256").update(readFileSync(join(directory,name))).digest("hex"),roster=capturePersistentFundedRetirementRosterV1(directory).map(entry=>({...entry,device:"999999999"})),mount=roster.find(entry=>entry.name==="m")!,intent={phase:"prepared",request:{directory},claim:{root:{dev:mount.device,ino:mount.inode,mode:mount.mode}},receiptSha256:digest("image.json"),stageSha256:digest("substrate-birth.json"),roster};
  const ports={lstatSync,join,dirname,renameSync:(a:string,b:string)=>{events.push("rename");renameSync(a,b);},unlinkSync,rmdirSync,capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1,nativeCreatorClaimAbsentV1:async()=>false,verifyRecoveredNativeCreatorClaimWitnessV1:async()=>{events.push("claim");},nativeImageMountModeAdmittedV1:(a:number,b:number)=>a===b,withNativeStorageSelectionAtV1:(_p:unknown,_s:unknown,run:Function)=>run(),nativeStorageMappedV1:async()=>false,requireNativeInactiveCapsuleReadersV1:async()=>{},requireArtifactDescriptorClosureV1:()=>{},syncNativeCleanupDirectoryV1:async()=>{},syncNativeSiblingParentDirectoryV1:async()=>{},readNativeImageRetirementFileV1:(p:string)=>({bytes:readFileSync(p)}),readNativeImageCustodyRecordV1,createHash,markFundedRetirementIntentAbsentV1:async(v:object)=>({...v,phase:"absent"}),fundedRetirementProtocolV1:{quarantineSuffix:".funded-retired"}};
  const run=new Function(...Object.keys(ports),js)(...Object.values(ports));expect((await run(intent,{},()=>{})).phase).toBe("absent");expect(events.indexOf("claim")).toBeGreaterThanOrEqual(0);expect(events.indexOf("claim")).toBeLessThan(events.indexOf("rename"));
 }finally{rmSync(root,{recursive:true,force:true});}
});
