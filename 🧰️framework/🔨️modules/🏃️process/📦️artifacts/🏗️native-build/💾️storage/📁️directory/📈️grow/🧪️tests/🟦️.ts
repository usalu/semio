/** 🧪️ Contract: raising the declared capacity of a directory partition replaces the anchor and then the receipt without touching content, a crash before any effect leaves the old valid state and a crash after any effect leaves either the old or the new valid state that recovery turns into exactly one of them, recovery is idempotent even when it is itself interrupted, cancellation is honored until the commit, and a pair that disagrees in another way is refused untouched; every effect is failed in turn, for the `linux` (exchange) and `win32` (journaled) platform ports.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeDirectoryAnchorBytesV1}from"../../🟦️.ts";
import type{NativeDirectoryPlatformPortV1}from"../../📋️contract/🟦️.ts";
import{NATIVE_DIRECTORY_GROW_V1,createNativeDirectoryGrowFilesV1,growNativeDirectoryV1,nativeDirectoryGrowPendingV1,recoverNativeDirectoryGrowV1,type NativeDirectoryGrowFilesV1}from"../🟦️.ts";

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const MiB=1048576,OLD=64*MiB,NEW=96*MiB;
class Died extends Error{}
const ports=(log:string[]):Readonly<Record<"linux"|"win32",NativeDirectoryPlatformPortV1>>=>({
 linux:{kind:"exchange",swap:()=>{},flush:path=>{log.push("flush");void path;},pending:()=>false,recover:()=>"clean",prepareVolume:()=>{}},
 win32:{kind:"journaled",swap:()=>{},flush:path=>{log.push("flush");void path;},pending:()=>false,recover:()=>"clean",prepareVolume:()=>{}}
});
const born=(platform:"linux"|"win32",caseFold?:"insensitive"):string=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"grow-")));roots.push(root);
 const directory=join(root,"d");mkdirSync(join(directory,"v"),{recursive:true});mkdirSync(join(directory,"m","content"),{recursive:true});writeFileSync(join(directory,"m","content","blob.bin"),"cache bytes");
 const row=statSync(join(directory,"v"),{bigint:true}),underlying={dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};
 writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD,underlying,...caseFold===undefined?{}:{caseFold}}));
 const anchor=statSync(join(directory,"fixed.dir"));
 writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,mountDirectory:underlying,platform,dev:anchor.dev,ino:anchor.ino,size:anchor.size,filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD})+"\n");
 return directory;
};
type StateV1=Readonly<{capacity:number;caseFold:string|null;consistent:boolean;strays:readonly string[];content:string;contentIno:number}>;
const observe=(directory:string):StateV1=>{
 const anchor=JSON.parse(readFileSync(join(directory,"fixed.dir"),"utf8")) as{filesystemBytes:number;maximumPhysicalBytes:number;caseFold?:string},receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as Record<string,number>,file=statSync(join(directory,"fixed.dir"));
 return{capacity:anchor.maximumPhysicalBytes,caseFold:anchor.caseFold??null,consistent:receipt.dev===file.dev&&receipt.ino===file.ino&&receipt.size===file.size&&receipt.filesystemBytes===anchor.filesystemBytes&&receipt.maximumPhysicalBytes===anchor.maximumPhysicalBytes&&anchor.filesystemBytes===anchor.maximumPhysicalBytes-MiB,strays:readdirSync(directory).filter(name=>name.endsWith(".next")).sort(),content:readFileSync(join(directory,"m","content","blob.bin"),"utf8"),contentIno:statSync(join(directory,"m","content","blob.bin")).ino};
};
const digest=(directory:string):string=>createHash("sha256").update(readFileSync(join(directory,"fixed.dir"))).update(readFileSync(join(directory,"image.json"))).digest("hex");
const recording=(real:NativeDirectoryGrowFilesV1,log:string[],crashAt?:number):NativeDirectoryGrowFilesV1=>{
 let count=0,dead=false;
 const wrap=<A extends unknown[],R>(name:string,call:(...args:A)=>R)=>(...args:A):R=>{
  if(dead)throw new Died("dead");
  count++;if(crashAt!==undefined&&count===crashAt){dead=true;throw new Died(name);}
  log.push(name+" "+String(args[0]).split("/").at(-1));return call(...args);
 };
 return{create:wrap("create",real.create),stat:wrap("stat",real.stat),read:wrap("read",real.read),rename:wrap("rename",real.rename),remove:wrap("remove",real.remove),flush:wrap("flush",real.flush)};
};
const happy=(platform:"linux"|"win32")=>{const directory=born(platform),log:string[]=[];growNativeDirectoryV1(directory,NEW,{files:recording(createNativeDirectoryGrowFilesV1(ports([])[platform]),log)});return{directory,log};};

test("a growth replaces the anchor, then the receipt, and flushes after each rename; content, case mode and identity of the content are untouched",()=>{
 for(const platform of["linux","win32"] as const){
  const flushes:string[]=[],steps:string[]=[],directory=born(platform,"insensitive"),before=observe(directory);
  const out=growNativeDirectoryV1(directory,NEW,{files:createNativeDirectoryGrowFilesV1(ports(flushes)[platform]),progress:(done,total)=>steps.push(done+"/"+total)});
  expect(out).toEqual({fromBytes:OLD,toBytes:NEW});
  expect(observe(directory)).toEqual({...before,capacity:NEW,consistent:true});
  expect(steps).toEqual(["0/4","1/4","2/4","3/4","4/4"]);
  expect(flushes).toEqual(["flush","flush"]);
  expect(JSON.parse(readFileSync(join(directory,"image.json"),"utf8"))).toMatchObject({filesystemBytes:NEW-MiB,maximumPhysicalBytes:NEW,platform});
  expect(JSON.parse(readFileSync(join(directory,"fixed.dir"),"utf8")).underlying).toEqual(JSON.parse(readFileSync(join(directory,"image.json"),"utf8")).mountDirectory);
  expect(nativeDirectoryGrowPendingV1(directory)).toBe(false);
  expect(recoverNativeDirectoryGrowV1(directory)).toBe("clean");
 }
});

test("the real filesystem effects of this host grow a partition end to end", ()=>{
 const directory=born("linux");
 growNativeDirectoryV1(directory,NEW);
 expect(observe(directory)).toMatchObject({capacity:NEW,consistent:true,strays:[],content:"cache bytes"});
});

test("every effect failed in turn leaves the old or the new valid state; recovery turns it into exactly one of them, keeps the content and is idempotent",()=>{
 for(const platform of["linux","win32"] as const){
  const{log}=happy(platform),total=log.length,commit=log.findIndex(line=>line==="rename fixed.dir.next")+1,receipt=log.findIndex(line=>line==="rename image.json.next")+1,stagedAnchor=log.findIndex(line=>line==="create fixed.dir.next")+1,stagedReceipt=log.findIndex(line=>line==="create image.json.next")+1;
  expect(commit).toBeGreaterThan(stagedAnchor);expect(stagedReceipt).toBeGreaterThan(commit);expect(receipt).toBeGreaterThan(stagedReceipt);expect(total).toBeGreaterThan(receipt);
  for(let crashAt=1;crashAt<=total;crashAt++){
   const directory=born(platform),initial=observe(directory),files=createNativeDirectoryGrowFilesV1(ports([])[platform]);
   expect(()=>growNativeDirectoryV1(directory,NEW,{files:recording(files,[],crashAt)}),"crash before effect "+crashAt).toThrow();
   const state=observe(directory),label=platform+" crash before effect "+crashAt+" of "+total+" ("+log[crashAt-1]+")";
   if(crashAt<=commit)expect({capacity:state.capacity,consistent:state.consistent},label).toEqual({capacity:OLD,consistent:true});
   else expect(state.capacity,label).toBe(NEW);
   if(crashAt>commit&&crashAt<=receipt)expect(state.consistent,label).toBe(false);
   if(crashAt>receipt)expect(state.consistent,label).toBe(true);
   if(crashAt>stagedAnchor&&crashAt<=commit)expect(state.strays,label).toEqual(["fixed.dir.next"]);
   if(crashAt>stagedReceipt&&crashAt<=receipt)expect(state.strays,label).toEqual(["image.json.next"]);
   expect(state.content,label).toBe("cache bytes");expect(state.contentIno,label).toBe(initial.contentIno);
   const expected=crashAt>commit&&crashAt<=receipt?"completed":state.strays.length>0?"rolled-back":"clean";
   expect(recoverNativeDirectoryGrowV1(directory,files),label).toBe(expected);
   const settled=observe(directory);
   expect(settled,label).toEqual({...initial,capacity:crashAt<=commit?OLD:NEW,consistent:true});
   const sealed=digest(directory);
   expect(recoverNativeDirectoryGrowV1(directory,files),label).toBe("clean");expect(digest(directory),label).toBe(sealed);
   expect(nativeDirectoryGrowPendingV1(directory,files),label).toBe(false);
  }
 }
});

test("a recovery that is itself interrupted at every effect is recovered by running it again",()=>{
 for(const platform of["linux","win32"] as const){
  const files=createNativeDirectoryGrowFilesV1(ports([])[platform]),{log}=happy(platform),commit=log.findIndex(line=>line==="rename fixed.dir.next")+1;
  const crashed=(crashAt:number):string=>{const directory=born(platform);expect(()=>growNativeDirectoryV1(directory,NEW,{files:recording(files,[],crashAt)})).toThrow();return directory;};
  for(let crashAt=1;crashAt<=log.length;crashAt++){
   const effects:string[]=[];recoverNativeDirectoryGrowV1(crashed(crashAt),recording(files,effects));
   for(let again=1;again<=effects.length;again++){
    const directory=crashed(crashAt),label=platform+" growth crash "+crashAt+" recovery crash "+again;
    expect(()=>recoverNativeDirectoryGrowV1(directory,recording(files,[],again)),label).toThrow();
    recoverNativeDirectoryGrowV1(directory,files);
    expect(observe(directory),label).toMatchObject({capacity:crashAt<=commit?OLD:NEW,consistent:true,strays:[],content:"cache bytes"});
   }
  }
 }
});

test("torn staging files are never trusted: they are removed and the committed anchor or the old state stands",()=>{
 for(const platform of["linux","win32"] as const){
  const files=createNativeDirectoryGrowFilesV1(ports([])[platform]),old=born(platform);
  writeFileSync(join(old,"fixed.dir.next"),"{\"version\":1,\"kind\":\"dir");writeFileSync(join(old,"image.json.next"),"{\"vers");
  expect(nativeDirectoryGrowPendingV1(old,files)).toBe(true);
  expect(recoverNativeDirectoryGrowV1(old,files)).toBe("rolled-back");expect(observe(old)).toMatchObject({capacity:OLD,consistent:true,strays:[]});
  const grown=born(platform),receiptRename=happy(platform).log.findIndex(line=>line==="rename image.json.next")+1;
  expect(()=>growNativeDirectoryV1(grown,NEW,{files:recording(files,[],receiptRename)})).toThrow();
  writeFileSync(join(grown,"image.json.next"),"{\"vers");
  expect(recoverNativeDirectoryGrowV1(grown,files)).toBe("completed");expect(observe(grown)).toMatchObject({capacity:NEW,consistent:true,strays:[]});
 }
});

test("cancellation is honored until the commit and never after it",()=>{
 for(const platform of["linux","win32"] as const){
  const files=createNativeDirectoryGrowFilesV1(ports([])[platform]),before=born(platform),controller=new AbortController();
  controller.abort();
  expect(()=>growNativeDirectoryV1(before,NEW,{files,signal:controller.signal})).toThrow();
  expect(observe(before)).toMatchObject({capacity:OLD,consistent:true,strays:[]});
  const staged=born(platform),early=new AbortController();
  expect(()=>growNativeDirectoryV1(staged,NEW,{files,signal:early.signal,progress:done=>{if(done===1)early.abort();}})).toThrow();
  expect(observe(staged)).toMatchObject({capacity:OLD,consistent:true,strays:[],content:"cache bytes"});
  const committed=born(platform),late=new AbortController(),out=growNativeDirectoryV1(committed,NEW,{files,signal:late.signal,progress:done=>{if(done===2)late.abort();}});
  expect(out.toBytes).toBe(NEW);expect(observe(committed)).toMatchObject({capacity:NEW,consistent:true,strays:[]});
 }
});

test("a target that is not larger, not aligned or out of bounds is refused with both languages and nothing changes",()=>{
 const directory=born("linux"),sealed=digest(directory),files=createNativeDirectoryGrowFilesV1(ports([]).linux);
 for(const target of[OLD,OLD-MiB,OLD+1,OLD+MiB/2,Number.NaN]){
  let message="";try{growNativeDirectoryV1(directory,target,{files});}catch(error){message=(error as Error).message;}
  expect(message,String(target)).toBe(NATIVE_DIRECTORY_GROW_V1.refusals.target.en+" / "+NATIVE_DIRECTORY_GROW_V1.refusals.target.de);
  expect(digest(directory)).toBe(sealed);
 }
 expect(()=>growNativeDirectoryV1(directory,2*1099511627776,{files})).toThrow();expect(digest(directory)).toBe(sealed);
});

test("an anchor and a receipt that disagree beyond an interrupted growth are refused untouched",()=>{
 const files=createNativeDirectoryGrowFilesV1(ports([]).linux),damage=(change:(receipt:Record<string,unknown>)=>void)=>{
  const directory=born("linux"),path=join(directory,"image.json"),receipt=JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;change(receipt);writeFileSync(path,JSON.stringify(receipt)+"\n");return directory;
 };
 const cases:readonly(readonly[string,(receipt:Record<string,unknown>)=>void])[]=[
  ["a receipt of another file",receipt=>{receipt.ino=Number(receipt.ino)+1;}],
  ["a receipt larger than its anchor",receipt=>{receipt.maximumPhysicalBytes=NEW;receipt.filesystemBytes=NEW-MiB;}],
  ["a receipt of another placeholder",receipt=>{receipt.mountDirectory={dev:"1",ino:"2",mode:16877};}],
  ["a receipt of another size and another file",receipt=>{receipt.size=Number(receipt.size)+7;}]
 ];
 for(const[name,change]of cases){
  const directory=damage(change),sealed=digest(directory);
  expect(()=>recoverNativeDirectoryGrowV1(directory,files),name).toThrow(NATIVE_DIRECTORY_GROW_V1.refusals.damaged.en);
  expect(()=>growNativeDirectoryV1(directory,NEW,{files}),name).toThrow(NATIVE_DIRECTORY_GROW_V1.refusals.damaged.de);
  expect(digest(directory),name).toBe(sealed);expect(nativeDirectoryGrowPendingV1(directory,files),name).toBe(false);
 }
 const missing=born("linux");rmSync(join(missing,"image.json"));expect(()=>recoverNativeDirectoryGrowV1(missing,files)).toThrow(NATIVE_DIRECTORY_GROW_V1.refusals.damaged.en);
});
