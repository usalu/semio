import{detachTestMountV1}from"../../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
/** 🪶️ Tests for image sparse. */
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,statfsSync}from"node:fs";
import{join}from"node:path";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import imageSchema from"../../../🧬️schema/🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};
import{nativeImageVolumeBytesV1}from"../../📏️capacity/🟦️.ts";
import{createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1}from"../../🤫️silence/🟦️.ts";
import{nativeImageAttachArgumentsV1,nativeImageAttachProgramV1}from"../../👤️owners/🟦️.ts";
import{nativeImageHdiutilProgramV1}from"../../🛠️hdiutil/🟦️.ts";
import{nativeImageBackingAllocatedBytesV1}from"../../../🪶️extent/🟦️.ts";
import catalog from"../../../../../../📖️texts/🔣️.json"with{type:"json"};
import{refuseProcessV1}from"../../../../../../📖️texts/🟦️.ts";
const initialLimit=134217728;
import{nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseGrowHostShortV1,nativeImageSparseInitialBytesV1}from"../🟦️.ts";
import hostShort from"./host-short.json"with{type:"json"};
test("only a host-short grow refusal is translated",()=>{for(const row of hostShort)expect(nativeImageSparseGrowHostShortV1(new Error(row.error),row.free,row.image)).toBe(row.short);});
test("SQLite independently agrees with the host-short corpus",()=>{const result=spawnSync("repo",["tools","exec","--light","python","--","-I",join(import.meta.dir,"host-short-oracle.py")],{encoding:"utf8"});expect(result.status).toBe(0);expect(result.stdout).toContain("seven cases passed");});
const protocol=schema.definitions.Protocol.const,unit=imageSchema.definitions.ImageProtocol.const.unitBytes,MiB=1048576,GiB=1073741824;
const env={PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"};
const run=(program:string,args:readonly string[])=>{const row=spawnSync(program,[...args],{encoding:"utf8",env});if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr);return row.stdout;};
const oracle=(root:string,probe:string,payload:number)=>JSON.parse(run("/usr/bin/python3",["-I",join(import.meta.dir,"🐍️.py"),root,probe,String(payload)]))as{swap:number;after:string[][];caseDistinct:string[];volumeBytes:number};
test("the corpus is schema-valid and the capacity model equals every measured sparse volume",()=>{
 expect(validateJsonSchemaSubset(schema.definitions.Corpus,fixture,schema)).toEqual([]);
 for(const row of fixture.measured){expect(row.backingBytes-row.imageBytes).toBe(protocol.trailerBytes);expect(row.volumeBytes).toBe(row.imageBytes);expect(nativeImageVolumeBytesV1(row.imageBytes)).toBe(row.volumeBytes);}
});
test("the creation size and the grow arguments are closed and unit-aligned",()=>{
 expect(nativeImageSparseInitialBytesV1(63*MiB)).toBe(63*MiB);expect(nativeImageSparseGrowArgumentsV1(63*MiB,"/x/fixed.dmg")).toBeNull();
 expect(nativeImageSparseGrowArgumentsV1(protocol.initialBytes,"/x/fixed.dmg")).toBeNull();
 expect(nativeImageSparseInitialBytesV1(25*GiB)).toBe(protocol.initialBytes);
 expect(nativeImageSparseGrowArgumentsV1(25*GiB,"/x/fixed.dmg")).toEqual(["resize","-size","25600m","/x/fixed.dmg"]);
 for(const bytes of[25*GiB+1,MiB]){let failure:unknown;try{nativeImageSparseInitialBytesV1(bytes);}catch(error){failure=error;}expect(failure).toMatchObject({code:"invalid",key:"process.nativeBuild.image-size-invalid",values:{bytes,minimum:imageSchema.definitions.ImageProtocol.const.minimumFilesystemBytes,unit}});}
 expect(nativeImageSparseAdmissionBytesV1(25*GiB)).toBe(25*GiB+protocol.initialBytes);expect(nativeImageSparseAdmissionBytesV1(8*MiB)).toBe(72*MiB);
 expect(nativeImageBackingAllocatedBytesV1({size:7})).toBe(7);expect(nativeImageBackingAllocatedBytesV1({size:7n})).toBe(7n);
 expect(unit).toBe(MiB);
});
test.skipIf(process.platform!=="darwin")("a real sparse image costs its content, keeps one flat file and the swap and case guarantees",()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("sparse"),"sparse-"))),seed=createNativeImageVolumeSilenceSeedV1();let root="";
 try{
  for(const row of fixture.measured.filter(item=>item.imageBytes<=2*GiB)){
   const image=join(directory,"fixed"+row.imageBytes+".dmg");root=join(directory,"m"+row.imageBytes);mkdirSync(root);
   run(nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1(row.imageBytes,image,seed.directory));
   const grow=nativeImageSparseGrowArgumentsV1(row.imageBytes,image);expect(grow).not.toBeNull();run(nativeImageHdiutilProgramV1,grow!);
   const file=lstatSync(image);expect(file.isFile()&&file.nlink===1).toBe(true);expect(file.size).toBe(row.backingBytes);
   expect(file.blocks*512).toBeLessThan(fixture.initialAllocatedLimitBytes);expect(nativeImageBackingAllocatedBytesV1(file)).toBe(row.backingBytes);
   const du=Number(run("/usr/bin/du",["-k",image]).split(/\s/u)[0])*1024;expect(du).toBe(file.blocks*512);
   run(nativeImageAttachProgramV1,nativeImageAttachArgumentsV1(root,image));
   try{
    const fs=statfsSync(root);expect(fs.blocks*fs.bsize).toBe(row.volumeBytes);
    const payload=row.imageBytes>=512*MiB?192*MiB:8*MiB,result=oracle(root,join(root,"probe"),payload);expect(result.swap).toBe(0);expect(result.after).toEqual([["y"],["x"]]);expect(result.caseDistinct).toEqual(["Case","case"]);expect(result.volumeBytes).toBe(row.volumeBytes);
    const grown=lstatSync(image);expect(grown.size).toBe(row.backingBytes);expect(grown.ino).toBe(file.ino);expect(grown.blocks*512).toBeLessThan(file.blocks*512+payload+64*MiB);if(payload>MiB*100)expect(grown.blocks*512).toBeGreaterThanOrEqual(100*MiB);
   }finally{run(nativeImageHdiutilProgramV1,["detach",root]);}
   expect(lstatSync(image).ino).toBe(file.ino);rmSync(image);
  }
 }finally{seed.dispose();detachTestMountV1(root,false);rmSync(directory,{recursive:true,force:true});}
},120000);
test.skipIf(process.platform!=="darwin")("the admission bound equals the free-space limit of the system `hdiutil resize` on a real seeded image",()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("sparse"),"limit-"))),seed=createNativeImageVolumeSilenceSeedV1(),image=join(directory,"fixed.dmg");
 try{
  run(nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1(protocol.initialBytes,image,seed.directory));
  const limits=run(nativeImageHdiutilProgramV1,["resize","-limits",image]).trim().split(/\s+/u).map(Number),maximumBytes=limits[2]*512,free=statfsSync(directory).bavail*statfsSync(directory).bsize;
  expect(Math.abs(maximumBytes-free-protocol.initialBytes)).toBeLessThan(GiB);
  const fits=Math.floor((free-GiB)/MiB)*MiB,exceeds=Math.ceil((free+GiB)/MiB)*MiB;
  expect(free).toBeGreaterThanOrEqual(nativeImageSparseAdmissionBytesV1(fits));expect(free).toBeLessThan(nativeImageSparseAdmissionBytesV1(exceeds));
  const attempt=(bytes:number)=>spawnSync(nativeImageHdiutilProgramV1,[...nativeImageSparseGrowArgumentsV1(bytes,join(directory,"probe"+bytes+".dmg"))!],{env});
  for(const bytes of[exceeds,fits]){run("/bin/cp",["-c",image,join(directory,"probe"+bytes+".dmg")]);const row=attempt(bytes);expect(row.status===0,String(bytes)+" "+row.stderr).toBe(bytes===fits);if(bytes===exceeds)expect(row.stderr.toString()).toContain("Invalid argument (22)");}
 }finally{seed.dispose();rmSync(directory,{recursive:true,force:true});}
},120000);
test("a host with too little free space is refused in English and German with the missing bytes, not with status 22",()=>{
 const entry=(catalog.messages as Record<string,{en:string;de:string}>)["nativeBuild.image-host-free-insufficient"]!;
 for(const text of[entry.en,entry.de])for(const name of["directory","availableGiB","requiredGiB","missingGiB"])expect(text).toContain("{"+name+"}");
 expect(entry.en).toContain("GiB free");expect(entry.de).toContain("GiB frei");
 const values={directory:"/x/store/b/r",availableGiB:"91.2",requiredGiB:"96.1",missingGiB:"4.9"};
 expect(refuseProcessV1("refused","nativeBuild.image-host-free-insufficient",values)).toMatchObject({code:"refused",key:"process.nativeBuild.image-host-free-insufficient",values});
});
test.skipIf(process.platform!=="darwin")("blocks freed inside a raw fixed image stay allocated on the host, and recreating the image returns them",()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("sparse"),"bloat-"))),seed=createNativeImageVolumeSilenceSeedV1(),mount=join(directory,"m");
 const make=(name:string)=>{const image=join(directory,name);run(nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1(2*GiB,image,seed.directory));run(nativeImageHdiutilProgramV1,nativeImageSparseGrowArgumentsV1(2*GiB,image)!);return image;};
 const allocated=(image:string)=>lstatSync(image).blocks*512;
 try{
  const first=make("first.dmg");mkdirSync(mount);run(nativeImageAttachProgramV1,nativeImageAttachArgumentsV1(mount,first));
  try{
   run("/bin/dd",["if=/dev/urandom","of="+join(mount,"big"),"bs=1m","count=400"]);run("/bin/sync",[]);
   const written=allocated(first);expect(written).toBeGreaterThan(350*MiB);
   rmSync(join(mount,"big"));run("/bin/sync",[]);
   const fs=statfsSync(mount),used=(fs.blocks-fs.bfree)*fs.bsize,kept=allocated(first);
   expect(kept).toBeGreaterThan(350*MiB);expect(used).toBeLessThan(100*MiB);
   expect(kept-used).toBeGreaterThan(250*MiB);
  }finally{run(nativeImageHdiutilProgramV1,["detach",mount]);}
  rmSync(first);const second=make("second.dmg");
  expect(allocated(second)).toBeLessThan(initialLimit);
 }finally{seed.dispose();detachTestMountV1(mount,false);rmSync(directory,{recursive:true,force:true});}
},180000);

test("retry grow: status 35 is retried 0.5, 1, 2 and 4 s apart and then given up, any other failure is thrown at once, success stops",async()=>{
 const failure=(status:number)=>Error("/usr/bin/hdiutil resize -size 1m x.dmg exited with status "+status+" signal null");
 const run=async(failures:readonly number[])=>{const pauses:number[]=[];let calls=0;const outcome=await nativeImageGrowRetryV1(async()=>{const status=failures[calls++];if(status!==undefined)throw failure(status);},async milliseconds=>{pauses.push(milliseconds);}).then(()=>"ok",error=>String(error.message));return{calls,pauses,outcome};};
 expect(await run([])).toEqual({calls:1,pauses:[],outcome:"ok"});
 expect(await run([35,35])).toEqual({calls:3,pauses:[500,1000],outcome:"ok"});
 expect(await run([35,35,35,35])).toEqual({calls:5,pauses:[500,1000,2000,4000],outcome:"ok"});
 const spent=await run([35,35,35,35,35,35]);expect(spent.calls).toBe(5);expect(spent.pauses).toEqual([500,1000,2000,4000]);expect(spent.outcome).toContain("status 35");
 const other=await run([35,22,35]);expect(other.calls).toBe(2);expect(other.outcome).toContain("status 22");
});
