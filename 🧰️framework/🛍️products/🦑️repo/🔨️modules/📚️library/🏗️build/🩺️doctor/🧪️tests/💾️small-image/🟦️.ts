/** 📉️ Contract: a directory image (Linux, Windows) born below the declared need of its platform raises itself between stages when the host has room, keeps every byte of its content, finishes or undoes a growth a crash interrupted, and is named `small` with image, size, need and host free space in both languages when the host has no room: the decision agrees with an independent Python model, and the pass is driven on real anchors and receipts for the `linux` and `win32` ports with the host free space, the bytes inside and the lease injected.
 * @see ../../🔎️probes/💾️storage/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import budget from"../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};
import{nativeDirectoryAnchorBytesV1}from"../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import{createNativeDirectoryGrowFilesV1,type NativeDirectoryGrowFilesV1}from"../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📈️grow/🟦️.ts";
import{doctorPortsV1}from"../../🔌️ports/🟦️.ts";
import{directoryGrowDecisionV1,growImagesV1,repairGrow,type DirectoryGrowWorldV1}from"../../🔎️probes/💾️storage/🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const MiB=1048576,GiB=1024*MiB,fresh=():string=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"small-")));roots.push(root);return root;};
const need=(platform:"linux"|"win32"):number=>(budget.partitions.dependencies as unknown as{needBytes:Record<string,number>}).needBytes[platform]!;
const folder=(root:string):string=>join(root,...budget.partitions.dependencies.directory.split("/"));
const born=(root:string,capacityBytes:number,platform:"linux"|"win32"):string=>{
 const directory=folder(root);mkdirSync(join(directory,"v"),{recursive:true});mkdirSync(join(directory,"m","content"),{recursive:true});writeFileSync(join(directory,"m","content","blob.bin"),"cache bytes");
 const row=statSync(join(directory,"v"),{bigint:true}),underlying={dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};
 writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({filesystemBytes:capacityBytes-MiB,maximumPhysicalBytes:capacityBytes,underlying}));
 const anchor=statSync(join(directory,"fixed.dir"));
 writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,mountDirectory:underlying,platform,dev:anchor.dev,ino:anchor.ino,size:anchor.size,filesystemBytes:capacityBytes-MiB,maximumPhysicalBytes:capacityBytes})+"\n");
 return directory;
};
const described=(directory:string):{capacity:number;consistent:boolean;strays:string[];content:string}=>{
 const anchor=JSON.parse(readFileSync(join(directory,"fixed.dir"),"utf8")) as{filesystemBytes:number;maximumPhysicalBytes:number},receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as Record<string,number>,file=statSync(join(directory,"fixed.dir"));
 return{capacity:anchor.maximumPhysicalBytes,consistent:receipt.dev===file.dev&&receipt.ino===file.ino&&receipt.size===file.size&&receipt.filesystemBytes===anchor.filesystemBytes&&receipt.maximumPhysicalBytes===anchor.maximumPhysicalBytes&&anchor.filesystemBytes===anchor.maximumPhysicalBytes-MiB,strays:readdirSync(directory).filter(name=>name.endsWith(".next")),content:readFileSync(join(directory,"m","content","blob.bin"),"utf8")};
};
const ports=(root:string,platform:"linux"|"win32",extra:Parameters<typeof doctorPortsV1>[1]={signal:new AbortController().signal})=>doctorPortsV1(root,{platform,environment:{...process.env,SEMIO_LANGUAGE:"en"},...extra});
const journaled=(log:string[]):NativeDirectoryGrowFilesV1=>createNativeDirectoryGrowFilesV1({kind:"journaled",swap:()=>{},flush:path=>{log.push("flush "+path);},pending:()=>false,recover:()=>"clean",prepareVolume:()=>{}});
const world=(overrides:DirectoryGrowWorldV1={}):DirectoryGrowWorldV1=>({hostFreeBytes:()=>100*1000*1000*1000,usedBytes:async()=>24*1000*1000*1000,lease:async()=>undefined,...overrides});

test("the growth decision agrees with its table and with an independent Python model",()=>{
 const python=Bun.which("python3")??Bun.which("python");if(python===null)throw Error("The growth oracle needs Python");
 const run=Bun.spawnSync([python,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(corpus))});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const model=JSON.parse(run.stdout.toString()) as Record<string,unknown>;
 for(const row of corpus.cases){
  const facts={...row.facts,hostFreeBytes:row.facts.hostFreeBytes??undefined};
  expect(directoryGrowDecisionV1(facts),row.name).toEqual(row.expected as never);expect(model[row.name],row.name).toEqual(row.expected);
 }
});

test("a directory image born below its need grows to the capacity of a new image with every byte of content in place, for the linux and win32 ports",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),log:string[]=[],steps:string[]=[],content=statSync(join(directory,"m","content","blob.bin")).ino;
  const rows=await growImagesV1(ports(root,platform,{signal:new AbortController().signal,progress:step=>steps.push(step)}),false,world({files:journaled(log)}));
  expect(rows).toEqual([{id:"dependencies",state:"grown",addedBytes:need(platform)-24*GiB}]);
  const after=described(directory);
  expect(after).toEqual({capacity:need(platform),consistent:true,strays:[],content:"cache bytes"});
  expect(statSync(join(directory,"m","content","blob.bin")).ino).toBe(content);
  expect(steps).toEqual([0,1,2,3,4].map(step=>`storage-grow:dependencies:${step}/4`));
  expect(log).toEqual(["flush "+directory,"flush "+directory]);
  expect(await growImagesV1(ports(root,platform),false,world({files:journaled([])}))).toEqual([]);
 }
});

test("a dry run names the image and changes nothing; a held image keeps its capacity and says so in both languages",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),before=described(directory);
  expect(await growImagesV1(ports(root,platform),true,world())).toEqual([{id:"dependencies",state:"grown",addedBytes:0}]);
  expect(described(directory)).toEqual(before);
  const rows=await growImagesV1(ports(root,platform),false,world({lease:async()=>"busy"}));
  expect(rows).toHaveLength(1);const row=rows[0]!;expect(row).toMatchObject({id:"dependencies",state:"skipped",kind:"held"});
  if(row.state!=="skipped")throw Error("skipped row expected");
  const[english,german]=row.note.split(" / ");expect(english).toContain("in use");expect(german).toContain("wird benutzt");
  expect(described(directory)).toEqual(before);
 }
});

test("a host without room names the image small with image, size, need and host free space in both languages and changes nothing",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),before=described(directory);
  for(const dryRun of[false,true]){
   const rows=await growImagesV1(ports(root,platform),dryRun,world({hostFreeBytes:()=>3*1000*1000*1000}));
   expect(rows).toHaveLength(1);const row=rows[0]!;expect(row).toMatchObject({id:"dependencies",state:"skipped",kind:"small"});
   if(row.state!=="skipped")throw Error("skipped row expected");
   expect(row.values).toEqual({image:"dependencies",from:24576,needed:Math.ceil(need(platform)/MiB),free:Math.floor(3*1000*1000*1000/MiB)});
   const[english,german]=row.note.split(" / ");
   for(const text of[english!,german!]){for(const part of["dependencies","24576",String(Math.ceil(need(platform)/MiB)),String(Math.floor(3*1000*1000*1000/MiB))])expect(text).toContain(part);expect(text).not.toContain("{");}
   expect(english).toContain("grows by itself");expect(german).toContain("wächst zwischen den Stufen von selbst");
  }
  expect(described(directory)).toEqual(before);
  const done=await repairGrow(ports(root,platform),false,world({hostFreeBytes:()=>3*1000*1000*1000}));
  expect(done).toMatchObject({removed:0,bytes:0,status:"unavailable"});expect(done.reason).toContain("grows by itself");expect(done.reason).toContain("wächst zwischen den Stufen von selbst");
 }
});

test("the repair reports the bytes a grown image gained and names nothing for an image that holds its need, a partition without an anchor or an absent partition",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh();born(root,24*GiB,platform);
  expect(await repairGrow(ports(root,platform),true,world())).toMatchObject({removed:1,bytes:0});
  expect(await repairGrow(ports(root,platform),false,world())).toEqual({removed:1,bytes:need(platform)-24*GiB});
  expect(await repairGrow(ports(root,platform),false,world())).toMatchObject({removed:0,bytes:0,status:"nothing"});
  const large=fresh();born(large,Math.ceil(need(platform)/GiB)*GiB+GiB,platform);
  expect(await growImagesV1(ports(large,platform),false,world())).toEqual([]);
  const bare=fresh();mkdirSync(folder(bare),{recursive:true});
  expect(await growImagesV1(ports(bare,platform),false,world())).toEqual([]);
  expect(await growImagesV1(ports(fresh(),platform),false,world())).toEqual([]);
 }
});

test("a pass cancelled before the commit leaves the old capacity and no staging file; one cancelled after it settles the receipt",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),before=described(directory),early=new AbortController();
  await expect(growImagesV1(ports(root,platform,{signal:early.signal,progress:step=>{if(step.endsWith("1/4"))early.abort();}}),false,world())).rejects.toThrow();
  expect(described(directory)).toEqual(before);
  const late=new AbortController();
  await expect(growImagesV1(ports(root,platform,{signal:late.signal,progress:step=>{if(step.endsWith("2/4"))late.abort();}}),false,world())).rejects.toThrow();
  expect(described(directory)).toEqual({capacity:need(platform),consistent:true,strays:[],content:"cache bytes"});
 }
});

test("a growth that a crash interrupted is finished or undone by the next pass and said in both languages",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),real=createNativeDirectoryGrowFilesV1();
  let creates=0,dead=false;
  const guard=<A extends unknown[],R>(call:(...args:A)=>R)=>(...args:A):R=>{if(dead)throw Error("the process died");return call(...args);};
  const dying:NativeDirectoryGrowFilesV1={create:guard((path:string,bytes:Uint8Array)=>{if(++creates===2){dead=true;throw Error("the process died");}real.create(path,bytes);}),stat:guard(real.stat),read:guard(real.read),rename:guard(real.rename),remove:guard(real.remove),flush:guard(real.flush)};
  expect(await growImagesV1(ports(root,platform),false,world({files:dying}))).toMatchObject([{id:"dependencies",state:"failed"}]);
  expect(described(directory)).toMatchObject({capacity:need(platform),consistent:false});
  const rows=await growImagesV1(ports(root,platform),false,world({files:real}));
  expect(rows).toHaveLength(1);const row=rows[0]!;expect(row).toMatchObject({id:"dependencies",state:"skipped",kind:"recovered"});
  if(row.state!=="skipped")throw Error("skipped row expected");
  const[english,german]=row.note.split(" / ");expect(english).toContain("finished");expect(german).toContain("abgeschlossen");expect(english).toContain(String(Math.floor(need(platform)/MiB)));
  expect(described(directory)).toEqual({capacity:need(platform),consistent:true,strays:[],content:"cache bytes"});
  const stray=fresh(),other=born(stray,Math.ceil(need(platform)/GiB)*GiB+GiB,platform);writeFileSync(join(other,"fixed.dir.next"),"half");
  const undone=await growImagesV1(ports(stray,platform),false,world({files:real}));
  expect(undone).toHaveLength(1);const second=undone[0]!;expect(second).toMatchObject({kind:"recovered"});
  if(second.state!=="skipped")throw Error("skipped row expected");
  expect(second.note.split(" / ")[0]).toContain("undone");expect(second.note.split(" / ")[1]).toContain("zurückgenommen");
  expect(described(other).strays).toEqual([]);
 }
});
