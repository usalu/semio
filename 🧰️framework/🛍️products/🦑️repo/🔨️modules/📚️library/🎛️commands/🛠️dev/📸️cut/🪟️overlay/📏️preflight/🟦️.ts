import {readdir,readlink,realpath,stat} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {checkoutSnapshotProtocolV1,requireCheckoutSnapshotRootV1,visitCheckoutSnapshotRowLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {playgroundOverlayProgressV1} from "../⏱️progress/🟦️.ts";
import { refuseDevV1 } from "../../../📖️texts/🟦️.ts";
import {generatedTypescriptLinkV1} from "../🔗️generated/🟦️.ts";
import {repositoryCachePartitionRelativePathV1,repositoryCachePartitionRootDataV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";

/** 📏️ Refuses a projected copied entry outside the physical path bound. */
export function assertProjectedOverlayPathV1(root:string,path:string):void{
 const destination=join(root,...path.split("/")),part=relative(root,destination),maximum=schema.definitions.Policy.const.maximumPathCharacters;
 if(!path||isAbsolute(path)||part===".."||part.startsWith(".."+sep)||isAbsolute(part))throw refuseDevV1("invalid","cut.invalid-captured-overlay-path",{detail:JSON.stringify(path.slice(0,1024))});
 if(destination.length>maximum)throw refuseDevV1("invalid","cut.playground-overlay-path-exceeds-256-characters",{detail:JSON.stringify({root:root.slice(0,1024),path:path.slice(0,1024),length:destination.length,maximum})});
}

/** 📁️ Checks every captured directory, including empty directories, with bounded parallel reads. */
export async function inspectPlaygroundOverlayDirectoriesV1(source:string,root:string,control:ResourceLeaseControl,visit:(path:string)=>void|Promise<void>):Promise<void>{
 const queue=[source],limit=schema.definitions.Policy.const.preflightConcurrency;let next=0;
 while(next<queue.length){
  checkResourceLeaseControl(control);const batch=queue.slice(next,next+limit);next+=batch.length;
  const results=await Promise.allSettled(batch.map(async directory=>{checkResourceLeaseControl(control);return readdir(directory,{withFileTypes:true});}));
  for(let i=0;i<results.length;i++){const result=results[i]!;if(result.status==="rejected")throw result.reason;const directory=batch[i]!;
   for(const entry of result.value.sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0)){checkResourceLeaseControl(control);if(!entry.isDirectory())continue;const path=join(directory,entry.name),relativePath=relative(source,path).split(sep).join("/");assertProjectedOverlayPathV1(root,relativePath);queue.push(path);const pending=visit(relativePath);if(pending)await pending;}
  }
  if(next>4096&&next*2>queue.length){queue.splice(0,next);next=0;}
 }
 checkResourceLeaseControl(control);
}

/** 🔗️ Checks captured source links and verifies owner-derived generated aliases. */
export async function inspectPlaygroundOverlayLinkV1(source:string,root:string,path:string,link:string,control:ResourceLeaseControl,products:readonly string[]=[]):Promise<void>{
 checkResourceLeaseControl(control);
 const segments=path.split("/"),destination=join(root,...segments),sourcePath=join(source,...segments);
 if(generatedTypescriptLinkV1(root,destination,link,products)){
  const actual=await readlink(sourcePath);
  checkResourceLeaseControl(control);
  if(actual!==link)throw refuseDevV1("failed","cut.playground-source-link-escapes-the-overlay",{detail:JSON.stringify(path.slice(0,1024))});
  return;
 }
 const target=resolve(dirname(destination),link),inside=relative(root,target);
 if(isAbsolute(inside)||inside===".."||inside.startsWith(".."+sep))throw refuseDevV1("failed","cut.playground-source-link-escapes-the-overlay",{detail:JSON.stringify(path.slice(0,1024))});
 const actual=await realpath(sourcePath),fromCut=relative(source,actual);checkResourceLeaseControl(control);
 if(isAbsolute(fromCut)||fromCut===".."||fromCut.startsWith(".."+sep))throw refuseDevV1("failed","cut.playground-source-link-escapes-the-overlay",{detail:JSON.stringify(path.slice(0,1024))});
}

/** ⏱️ Coalesces preflight reporting while retaining bounded cooperative yields. */
export function playgroundOverlayPreflightProgressV1(control:ResourceLeaseControl,now:()=>number=()=>performance.now()){
 const policy=schema.definitions.Policy.const,report=playgroundOverlayProgressV1(control,"playground:overlay-preflight",policy.progressIntervalMilliseconds,now);let count=0;
 return {start:()=>report("start"),visit:()=>{checkResourceLeaseControl(control);if(++count%policy.progressEvery===0)return (async()=>{await report("progress");await control.yieldContinuation();checkResourceLeaseControl(control);})();},finish:()=>report("finish")};
}

/** 🔍️ Checks authenticated captured rows against the projected owned overlay. */
export async function inspectPlaygroundOverlayRowsV1(workspace:string,source:string,digest:string,root:string,control:ResourceLeaseControl):Promise<void>{
 checkResourceLeaseControl(control);const proof=await requireCheckoutSnapshotRootV1(source,workspace);if(proof.digest!==digest)throw refuseDevV1("invalid","cut.actual-held-source-cut-required");
 const protocol=checkoutSnapshotProtocolV1(),rowsPath=join(source,protocol.rowsName),size=(await stat(rowsPath)).size;
 if(size>schema.definitions.Policy.const.maximumReceiptBytes)throw refuseDevV1("invalid","cut.bounded-playground-overlay-receipt-required");
 for(const name of [protocol.rowsName,protocol.receiptName])assertProjectedOverlayPathV1(root,name);
 const progress=playgroundOverlayPreflightProgressV1(control);await progress.start();
 const products=[join(workspace,repositoryCachePartitionRelativePathV1("products")),repositoryCachePartitionRootDataV1(workspace,"products")];
 const links:{path:string;target:string}[]=[];const flushLinks=async()=>{const batch=links.splice(0),results=await Promise.allSettled(batch.map(row=>inspectPlaygroundOverlayLinkV1(source,root,row.path,row.target,control,products)));for(const result of results)if(result.status==="rejected")throw result.reason;};
 const observed=await visitCheckoutSnapshotRowLinesV1(source,size,control.signal,line=>{
  if(!line)return;checkResourceLeaseControl(control);const parts=line.split("\t"),[kind,path]=parts;
  if(!path||kind!=="f"&&kind!=="l"||parts.length!==(kind==="f"?4:3))throw refuseDevV1("invalid","cut.invalid-captured-overlay-receipt-row");
  assertProjectedOverlayPathV1(root,path);
  if(kind==="l"&&!path.split("/").includes("node_modules")){
   links.push({path,target:parts[2]!});if(links.length>=schema.definitions.Policy.const.preflightConcurrency)return (async()=>{await flushLinks();await progress.visit();})();
  }
  return progress.visit();
 });
 if(observed.bytes!==size||observed.digest!==digest)throw refuseDevV1("failed","cut.captured-overlay-receipt-changed");
 await flushLinks();
 await inspectPlaygroundOverlayDirectoriesV1(source,root,control,progress.visit);
 checkResourceLeaseControl(control);await progress.finish();checkResourceLeaseControl(control);
}
