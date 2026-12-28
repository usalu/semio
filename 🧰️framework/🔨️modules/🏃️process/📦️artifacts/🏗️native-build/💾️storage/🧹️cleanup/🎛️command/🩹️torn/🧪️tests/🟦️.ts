import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{basename,join}from"node:path";
import type{PartitionMovePortsV1}from"../../../../../../../🔒️leases/🚚️moves/🟦️.ts";
import type{PartitionUseV1}from"../../../../../../../🔒️leases/🔎️holders/🟨️.mjs";
import corpus from"./🔣️.json";
import guard from"./🛡️guard.json";
import ages from"./🕰️ages.json";
import{systemPartitionPortsV1}from"../../../../../../../🔒️leases/🔎️holders/🟨️.mjs";
import{systemPartitionMovePortsV1}from"../../../../../../../🔒️leases/🚚️moves/🟦️.ts";
import{realpathSync,utimesSync}from"node:fs";
import schema from"../🧬️schema/🔣️.json";
import{decideNativeTornReceiverV1,observeNativeTornReceiverV1,retireNativeTornReceiverV1,type NativeTornReceiverFactsV1,type NativeTornReceiverVerdictV1}from"../🟦️.ts";

const free:PartitionMovePortsV1={use:()=>({state:"free"}),now:()=>0,say:()=>{}};

const noted=(folder:string):unknown=>existsSync(folder+".origin.json")?JSON.parse(readFileSync(folder+".origin.json","utf8")):undefined;

test("torn receiver verdict vectors match the schema, an independent SQL oracle and the implementation",()=>{
 const validate=new Ajv({strict:true}).compile<NativeTornReceiverFactsV1&{name:string;verdict:NativeTornReceiverVerdictV1}>(schema.definitions.Case),db=new Database(":memory:"),oracle=db.query(`SELECT CASE WHEN ?1='valid' AND ?2='file' THEN 'intact' WHEN ?3 OR ?4 OR ?5 OR ?2='other' THEN 'refuse' WHEN ?1='absent' AND ?2='absent' THEN 'intact' WHEN ?6 THEN 'retire' ELSE 'defer' END AS verdict`);
 try{for(const authored of corpus.cases){const row:unknown=authored;if(!validate(row))throw Error(authored.name+": "+JSON.stringify(validate.errors));expect((oracle.get(row.receipt,row.backing,row.alternate?1:0,row.attached?1:0,row.mounted?1:0,row.exclusive?1:0)as{verdict:string}).verdict).toBe(row.verdict);expect(decideNativeTornReceiverV1(row)).toBe(row.verdict);}}finally{db.close();}
 expect(new Set(corpus.cases.map(row=>row.verdict))).toEqual(new Set(["intact","defer","retire","refuse"]));
});

test("physical receivers observe into the verdict and an unowned torn one is retired for a fresh birth",()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-torn-")),valid=(authored:unknown)=>(authored as{size?:number}).size!==undefined;
 const at=(name:string)=>{const directory=join(parent,name);mkdirSync(directory);mkdirSync(join(directory,"m"));return{directory,image:join(directory,"fixed.dmg"),receipt:join(directory,"image.json"),root:join(directory,"m")};};
 const observe=(row:ReturnType<typeof at>,exclusive=true,attached=false)=>observeNativeTornReceiverV1({...row,exclusive,validate:valid,attached:()=>attached});
 try{
  const bare=at("bare"),torn=at("torn"),old=at("old"),pair=at("pair"),other=at("other"),mixed=at("mixed"),linked=at("linked"),big=at("big");
  writeFileSync(torn.image,"x");
  writeFileSync(old.image,"x");writeFileSync(old.receipt,'{"version":1}');
  writeFileSync(pair.image,"x");writeFileSync(pair.receipt,'{"size":1}');
  mkdirSync(other.image);
  writeFileSync(mixed.image,"x");writeFileSync(join(mixed.directory,"fixed.dir"),"x");
  writeFileSync(linked.image,"x");symlinkSync(parent,join(linked.root,"link"));
  writeFileSync(big.image,"x");writeFileSync(big.receipt,"x".repeat(5000));
  expect(observe(bare)).toEqual({receipt:"absent",backing:"absent",alternate:false,attached:false,mounted:false,exclusive:true});
  expect(decideNativeTornReceiverV1(observe(bare))).toBe("intact");
  expect(decideNativeTornReceiverV1(observe(bare,true,true))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observe(pair))).toBe("intact");
  expect(decideNativeTornReceiverV1(observe(torn))).toBe("retire");expect(decideNativeTornReceiverV1(observe(torn,false))).toBe("defer");
  expect(observe(old).receipt).toBe("invalid");expect(decideNativeTornReceiverV1(observe(old))).toBe("retire");
  expect(observe(big).receipt).toBe("invalid");
  expect(decideNativeTornReceiverV1(observe(torn,true,true))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observeNativeTornReceiverV1({...torn,exclusive:true,validate:valid,attached:()=>{throw Error("inventory unreadable");}}))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observe(other))).toBe("refuse");expect(decideNativeTornReceiverV1(observe(mixed))).toBe("refuse");
  const hollow=at("hollow");writeFileSync(hollow.receipt,"{}");
  const gone=retireNativeTornReceiverV1(hollow.directory,hollow.root,undefined,free);
  expect(gone.removed).toBe(true);expect(existsSync(hollow.directory)).toBe(false);expect(existsSync(gone.retained)).toBe(false);
  const whole=retireNativeTornReceiverV1(torn.directory,torn.root,undefined,free);
  expect(whole.removed).toBe(false);expect(existsSync(torn.directory)).toBe(false);expect(existsSync(join(whole.retained,"fixed.dmg"))).toBe(true);
  const kept=retireNativeTornReceiverV1(linked.directory,linked.root,undefined,free);
  expect(kept.removed).toBe(false);expect(existsSync(linked.directory)).toBe(false);expect(existsSync(join(kept.retained,"fixed.dmg"))).toBe(true);
  expect(readdirSync(parent).filter(name=>name.startsWith("torn-")&&!name.endsWith(".origin.json")).sort()).toEqual([whole,kept].map(row=>basename(row.retained)).sort());
 }finally{rmSync(parent,{recursive:true,force:true});}
});

test("only the unmounted attachment of a backing that was never published is released, under the exclusive lease",async()=>{
 const{releasesNativeTornAttachmentV1}=await import("../🟦️.ts"),cases=(await import("./🫳️release.json")).default as (Parameters<typeof decideNativeTornReceiverV1>[0]&{release:boolean})[];
 for(const{release,...facts}of cases){
  expect(releasesNativeTornAttachmentV1(facts)).toBe(release);
  if(release)expect(decideNativeTornReceiverV1({...facts,attached:false,mounted:false})).toBe("retire");
 }
});

test.skipIf(process.platform!=="darwin")("a creation cut off after any of its steps is born anew on the next start",async()=>{
 const{healNativeTornReceiverV1}=await import("../🟦️.ts"),{detachStrandedNativeImageV1}=await import("../../../../🍎️image/🔗️attach/🟦️.ts");
 const{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}=await import("node:fs"),{join}=await import("node:path"),{tmpdir}=await import("node:os");
 const run=async(program:string,args:readonly string[])=>{const done=spawnSync(program,[...args],{encoding:"utf8"});if(done.status!==0)throw Error(`${program} ${args.join(" ")}: ${done.stdout}${done.stderr}`);return done.stdout;};
 const listed=(image:string)=>spawnSync("/usr/bin/hdiutil",["info","-plist"],{encoding:"utf8"}).stdout.includes(image);
 const make=(image:string)=>run("/usr/bin/hdiutil",["create","-size","600m","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","semio",image]);
 const steps:Record<string,(image:string,mount:string)=>Promise<unknown>>={
  "a partial backing":async image=>writeFileSync(image,"cut off"),
  "a complete backing":image=>make(image),
  "attached without a mount":async image=>{await make(image);await run("/usr/sbin/diskutil",["image","attach","--noMount","--nobrowse",image]);},
  "mounted without a receipt":async(image,mount)=>{await make(image);await run("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountPoint",mount,image]);},
 };
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-torn-")));
 try{
  for(const[index,[step,interrupted]]of Object.entries(steps).entries()){
   const directory=join(root,String(index)),image=join(directory,"fixed.dmg"),mount=join(directory,"m");
   mkdirSync(mount,{recursive:true});await interrupted(image,mount);
   const observe=()=>observeNativeTornReceiverV1({directory,image,receipt:join(directory,"image.json"),root:mount,exclusive:true,validate:()=>true,attached:()=>listed(image)});
   const verdict=await healNativeTornReceiverV1(observe,async()=>{await detachStrandedNativeImageV1(run,image);});
   expect([step,verdict,listed(image)]).toEqual([step,"retire",false]);
   retireNativeTornReceiverV1(directory,mount,undefined,free);
   expect([step,existsSync(directory)]).toEqual([step,false]);
  }
 }finally{
  for(let index=0;index<4;index++){const image=join(root,String(index),"fixed.dmg");if(listed(image))await detachStrandedNativeImageV1(run,image);}
  rmSync(root,{recursive:true,force:true});
 }
},240000);

test("a torn receiver is moved only while nobody works in it and dropped only when it is an empty envelope, as an independent Python model decides",()=>{
 const results=guard.cases.map(row=>{
  const parent=mkdtempSync(join(tmpdir(),"semio-torn-")),directory=join(parent,"r");
  try{
   mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"image.json"),"{}");
   for(const[path,body]of Object.entries(row.files as Record<string,string>)){mkdirSync(join(directory,path,".."),{recursive:true});writeFileSync(join(directory,path),body);}
   const answers=[...row.answers]as PartitionUseV1[],asked:{own?:string;writesSinceMs?:number}[]=[],ports:PartitionMovePortsV1={use:request=>{asked.push(request);return answers.shift()!;},now:()=>0,say:()=>{}};
   let outcome="",refusal="";
   try{const done=retireNativeTornReceiverV1(directory,join(directory,"m"),"native-fixed-image:r",ports);outcome=done.removed?"deleted":"retained";expect(existsSync(done.retained),row.name).toBe(!done.removed);expect(noted(done.retained),row.name).toEqual(done.removed?undefined:{version:1,step:"retireNativeTornReceiverV1",cause:"torn-receiver",atMs:0});if(done.removed)expect(readdirSync(parent),row.name).toEqual([]);}
   catch(error){refusal=(error as Error).message;expect(readdirSync(parent),row.name).toEqual(["r"]);outcome=asked.length===1?"stays":"returned";}
   for(const[path,body]of Object.entries(row.files as Record<string,string>))if(outcome!=="deleted")expect(readFileSync(join(outcome==="retained"?join(parent,readdirSync(parent).find(name=>!name.endsWith(".origin.json"))!):directory,path),"utf8"),row.name).toBe(body);
   if(refusal)expect(refusal,row.name).toContain("partition-move.content-stays-");
   expect(asked.every(request=>request.own==="native-fixed-image:r"),row.name).toBe(true);
   return{outcome,quiet:asked[0]!.writesSinceMs===undefined};
  }finally{rmSync(parent,{recursive:true,force:true});}
 });
 expect(results).toEqual(guard.cases.map(row=>({outcome:row.outcome,quiet:row.quiet})));
 const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(guard.cases),encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(results);
});

test("the age of the loose files decides, never that of an unattached image, and an image held open keeps everything in place",()=>{
 if(process.platform==="win32")return;
 for(const row of ages.cases){
  const parent=realpathSync(mkdtempSync(join(tmpdir(),"semio-ages-"))),directory=join(parent,"r");
  try{
   mkdirSync(join(directory,"m"),{recursive:true});
   for(const[path,age]of Object.entries(row.files as Record<string,string>)){const at=join(directory,path);writeFileSync(at,"x");if(age==="old"){const then=new Date(Date.now()-3_600_000);utimesSync(at,then,then);}}
   const open=row.held===null?[]:[{pid:16,command:"repo",fd:"3",path:join(directory,row.held)}],ports=systemPartitionMovePortsV1(undefined,{...systemPartitionPortsV1,platform:"darwin",open:()=>({rows:open})});
   const run=():string=>{const done=retireNativeTornReceiverV1(directory,join(directory,"m"),undefined,ports);return done.removed?"deleted":"retained";};
   let outcome="stays";try{outcome=run();}catch(error){expect((error as Error).message,row.name).toContain("partition-move.content-stays-");}
   expect(outcome,row.name).toBe(row.outcome);
  }finally{rmSync(parent,{recursive:true,force:true});}
 }
});
