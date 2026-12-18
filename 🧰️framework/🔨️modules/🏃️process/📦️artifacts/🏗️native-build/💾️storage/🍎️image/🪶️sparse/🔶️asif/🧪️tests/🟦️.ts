/** 🔶️ Tests for the ASIF birth of a native cache image. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🔣️.json"with{type:"json"};
import{createNativeImageVolumeSilenceSeedV1}from"../../../🤫️silence/🟦️.ts";
import{nativeImageIsAsifV1}from"../../../🩺️storagekit/🟦️.ts";
import{createNativeImageDarwinKickPortV1,kickNativeImageV1}from"../../../👟️kick/🟦️.ts";
import{nativeImageAsifBlankArgumentsV1,nativeImageAsifCaseProbeArgumentsV1,nativeImageAsifNoMountArgumentsV1,nativeImageAsifFormatArgumentsV1,nativeImageAsifDetachArgumentsV1,nativeImageAsifMagicV1,nativeImageAsifSupportedV1,nativeImageBirthPlanV1,nativeImageDarwinMajorV1,nativeImageIsAsifFileV1,runNativeImageBirthV1}from"../🟦️.ts";
const oracle=()=>{const run=spawnSync("/usr/bin/python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout)as{plans:[string,string[]][][];platforms:boolean[];blank:string[][];caseProbe:string[][];deviceCommands:string[][][]};};
test("the birth plan of every fixture case equals the independent Python model: legacy seeds in place and stretches with hdiutil, ASIF seeds in a staging directory, converts and stretches with diskutil",()=>{
 const expected=oracle().plans;
 fixture.cases.forEach((c,index)=>{
  const plan=nativeImageBirthPlanV1(c);
  expect(plan.steps.map(step=>[step.program,[...step.args]])).toEqual(expected[index]!);
  expect(plan.stagingImage).toBe(c.asif?join(c.staging,"seed.dmg"):null);
 });
});
test("only macOS from Darwin 25 on births ASIF images; Linux and Windows keep their own mechanisms",()=>{
 const expected=oracle().platforms;
 fixture.platforms.forEach((row,index)=>expect(nativeImageAsifSupportedV1(row.platform,row.darwinMajor??Number.NaN)).toBe(expected[index]!));
 expect(nativeImageDarwinMajorV1("25.1.0")).toBe(25);expect(Number.isNaN(nativeImageDarwinMajorV1("x"))).toBe(true);
});
test("the ASIF header is recognised whatever the file is called, and nothing else is",()=>{
 expect(nativeImageAsifMagicV1(Buffer.from("shdw\x00\x00\x00\x01"))).toBe(true);expect(nativeImageAsifMagicV1(Buffer.alloc(8))).toBe(false);expect(nativeImageAsifMagicV1(Buffer.from("sh"))).toBe(false);
 const directory=mkdtempSync(join(tmpdir(),"asif-magic-"));
 try{
  writeFileSync(join(directory,"fixed.dmg"),Buffer.from("shdw\x00\x00\x00\x01"));writeFileSync(join(directory,"raw.dmg"),Buffer.alloc(16));
  expect(nativeImageIsAsifFileV1(join(directory,"fixed.dmg"))).toBe(true);expect(nativeImageIsAsifV1(join(directory,"fixed.dmg"))).toBe(true);
  expect(nativeImageIsAsifFileV1(join(directory,"raw.dmg"))).toBe(false);expect(nativeImageIsAsifV1(join(directory,"raw.dmg"))).toBe(false);expect(nativeImageIsAsifV1(join(directory,"gone.asif"))).toBe(false);expect(nativeImageIsAsifFileV1(join(directory,"gone.dmg"))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a failed step still removes the staging directory and the later steps do not run",async()=>{
 const log:string[]=[];
 await expect(runNativeImageBirthV1({asif:true,filesystemBytes:134217728,image:"/c/f",seed:"/s"},async program=>{log.push(program);if(program.endsWith("diskutil"))throw Error("boom");},{makeStaging:()=>"/t",removeStaging:directory=>{log.push("rm "+directory);}})).rejects.toThrow("boom");
 expect(log).toEqual(["/usr/bin/hdiutil","/usr/sbin/diskutil","rm /t"]);
});
const darwin=process.platform==="darwin"&&nativeImageAsifSupportedV1("darwin",nativeImageDarwinMajorV1());
test.skipIf(!darwin)("empirical canary: a mounted ASIF image born by the birth plan is user-owned, case-sensitive, and returns a deleted 128 MiB file to the host while it stays mounted",async()=>{
 const root=mkdtempSync(join(tmpdir(),"asif-canary-")),image=join(root,"fixed.dmg"),mount=join(root,"m"),run=(program:string,args:readonly string[])=>{const row=spawnSync(program,[...args],{encoding:"utf8"});if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr+row.stdout);return Promise.resolve(row.stdout);};
 const seed=createNativeImageVolumeSilenceSeedV1();mkdirSync(mount);
 try{
  await runNativeImageBirthV1({asif:true,filesystemBytes:1073741824,image,seed:seed.directory},run);
  expect(nativeImageIsAsifFileV1(image)).toBe(true);
  await run("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",mount,image]);
  try{
   expect(statSync(mount).uid).toBe(process.getuid!());
   writeFileSync(join(mount,"CaseA"),"a");writeFileSync(join(mount,"casea"),"b");expect(readFileSync(join(mount,"CaseA"),"utf8")).toBe("a");
   const blocks=()=>statSync(image).blocks*512,fileName=join(mount,"canary.bin");
   writeFileSync(fileName,Buffer.alloc(128*1048576,7));const written=blocks();rmSync(fileName);
   const port=createNativeImageDarwinKickPortV1({image,mountPoint:mount,run});
   const outcome=await kickNativeImageV1(port,{check:()=>{}});
   expect(written).toBeGreaterThan(100*1048576);expect(outcome.afterBytes).toBeLessThan(written-100*1048576);expect(existsSync(fileName)).toBe(false);
  }finally{await run("/usr/bin/hdiutil",["detach",mount,"-force"]).catch(()=>undefined);}
 }finally{seed.dispose();rmSync(root,{recursive:true,force:true});}
},120000);

test("direct blank ASIF arguments match the independent Python oracle and remain unformatted",()=>{const expected=oracle().blank;fixture.blank.forEach((row,index)=>expect(nativeImageAsifBlankArgumentsV1(row.filesystemBytes,row.image)).toEqual(expected[index]!));expect(()=>nativeImageAsifBlankArgumentsV1(1,"/x")).toThrow();});

test("the APFSX case probe stays a distinct candidate command",()=>{const expected=oracle().caseProbe;fixture.blank.forEach((row,index)=>expect(nativeImageAsifCaseProbeArgumentsV1(row.filesystemBytes,row.image)).toEqual(expected[index]!));});

test("device command arguments preserve the proven whole-disk target",()=>{const expected=oracle().deviceCommands;fixture.deviceCommands.forEach((row,index)=>expect([nativeImageAsifNoMountArgumentsV1(row.image),nativeImageAsifFormatArgumentsV1(row.device,row.name),nativeImageAsifDetachArgumentsV1(row.device)]).toEqual(expected[index]!));for(const bad of ["/dev/disk22s1","disk22","/dev/disk22;echo"]){expect(()=>nativeImageAsifFormatArgumentsV1(bad,"semio-asif-0123456789abcdef01234567")).toThrow();expect(()=>nativeImageAsifDetachArgumentsV1(bad)).toThrow();}expect(()=>nativeImageAsifFormatArgumentsV1("/dev/disk22","semio")).toThrow();});
