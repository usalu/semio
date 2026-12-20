/** 🔔️ Runs the acceptance attestor once an owned launch serves the receipt from its current source cut. */
import {open} from "node:fs/promises";
import {basename,join} from "node:path";

const [label,logPath,pidText,origin,heldDigest]=Bun.argv.slice(2);
const pid=Number(pidText),root=process.cwd();
if(!label||!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(label)||!logPath||!Number.isSafeInteger(pid)||pid<=1||!origin)throw Error("Expected label, launch log, owner PID and loopback origin");
const base=new URL(origin);
if(base.protocol!=="http:"||base.hostname!=="127.0.0.1"||base.pathname!=="/"||base.search||base.hash)throw Error("Expected loopback HTTP origin");
const endpoint=new URL(["🔌️plugin-modules","🖍️draw","🧾️receipt.json"].map(encodeURIComponent).join("/"),base);
const {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const checkoutBase=checkoutSnapshotBaseV1(root),normalizedBase=checkoutBase.replaceAll("\\","/");
const escape=(text:string)=>text.replace(/[-/\\^$*+?.()|[\]{}]/gu,letter=>"\\"+letter);
const references=new RegExp(escape(normalizedBase)+"/([a-f0-9]{"+checkoutSnapshotProtocolV1().idCharacters+"})(?=/|[\\s)])","gu");
const launch=await open(logPath,"r");
const heldByLaunch=(id:string)=>Bun.file(join(checkoutBase,checkoutSnapshotProtocolV1().holdersName,id,String(pid))).exists();
console.log("Watching Draw launch "+pid);

type DrawCut=Readonly<{root:string;digest:string;model:string;modules:string}>;
async function observe(cut:string):Promise<DrawCut>{
 const {digest}=await Bun.file(join(cut,".snapshot.json")).json();
 if(typeof digest!=="string"||!/^[a-f0-9]{64}$/u.test(digest)||checkoutSnapshotIdV1(digest)!==basename(cut))throw Error("Expected an authored held Draw source digest");
 const load=(path:string)=>import(join(cut,path)),identity={version:1,sourceDigest:digest};
 const [{repositoryCachePartitionRootDataV1},{sourceCutProductsRootV1},{componentModelLayoutV1},{browserProductRootsV1}]=await Promise.all([
  load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"),
  load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts"),
  load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts"),
  load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts")
 ]);
 const products=sourceCutProductsRootV1(repositoryCachePartitionRootDataV1(root,"products"),identity);
 const model=componentModelLayoutV1(products,{version:1,mode:"prototype",pluginId:"draw",cratePath:"🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust"}).directory;
 return {root:cut,digest,model,modules:join(browserProductRootsV1(root,"prototype",identity).modules,"🖍️draw")};
}

async function livePin(cut:DrawCut):Promise<string|undefined>{
 const head=Bun.file(join(cut.model,"head.json")),browser=Bun.file(join(cut.modules,"🧾️receipt.json"));
 if(!await head.exists()||!await browser.exists())return;
 const {generation}=await head.json();
 if(typeof generation!=="string"||!/^[a-f0-9]+$/u.test(generation))throw Error("Expected an authored Draw model generation");
 const model=Bun.file(join(cut.model,generation,"🧾️receipt.json"));
 if(!await model.exists())return;
 const expected=await model.json(),published=await browser.json();
 const pin=expected.wasmSha256;
 if(typeof pin!=="string"||!/^[a-f0-9]{64}$/u.test(pin)||JSON.stringify(expected)!==JSON.stringify(published))return;
 const response=await fetch(endpoint,{cache:"no-store",signal:AbortSignal.timeout(2500)}).catch(()=>undefined);
 if(response?.ok&&JSON.stringify(await response.json().catch(()=>undefined))===JSON.stringify(published))return pin;
}

const chunk=Buffer.alloc(64*1024),decoder=new TextDecoder();
let offset=0,trailing="",current:DrawCut|undefined;
try{
 if(heldDigest!==undefined){
  if(!/^[a-f0-9]{64}$/u.test(heldDigest))throw Error("Expected an exact held source digest");
  const id=checkoutSnapshotIdV1(heldDigest);
  if(!await heldByLaunch(id))throw Error("The launch does not hold that source cut");
  current=await observe(join(checkoutBase,id));
  if(current.digest!==heldDigest)throw Error("The held source cut digest changed");
  console.log("Launch cut "+current.digest);
 }
 while(true){
  let bytes:number;
  while(heldDigest===undefined&&(bytes=(await launch.read(chunk,0,chunk.length,offset)).bytesRead)>0){
   offset+=bytes;
   const lines=(trailing+decoder.decode(chunk.subarray(0,bytes),{stream:true})).split("\n");
   trailing=lines.pop()!;
   for(const line of lines){
    const paths=line.replaceAll("\\\\","/").replaceAll("\\","/").matchAll(references);
    for(const [,id] of paths){
     const path=join(checkoutBase,id!);
     if(path!==current?.root&&await heldByLaunch(id!)){
      current=await observe(path);
      console.log("Launch cut "+current.digest);
     }
    }
   }
  }
  if(current&&await heldByLaunch(checkoutSnapshotIdV1(current.digest))){
   const pin=await livePin(current);
   if(pin&&await heldByLaunch(checkoutSnapshotIdV1(current.digest))){
    console.log("Current Draw browser receipt is reachable for "+pin+"; starting Editor and Viewer in English and German.");
    const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dir,"attest-draw-cut.ts"),label,current.root,current.digest,pin,base.href],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});
    process.exitCode=await child.exited;
    break;
   }
  }
  try{process.kill(pid,0);}catch{throw Error("The owned Draw launch ended before its browser receipt became reachable");}
  await Bun.sleep(3000);
 }
}finally{await launch.close();}
