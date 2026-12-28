import {createHash} from "node:crypto";
import {join,relative,isAbsolute,sep} from "node:path";
import {realpath} from "node:fs/promises";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,readCheckoutSnapshotRowsV1,withExistingCheckoutSnapshotV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readPhysicalFileV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {cargoLockReachableEquivalentV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔒️lock/🔍️equivalence/🟦️.ts";
import {componentSourcesV1} from "../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../📸️provenance/🟦️.ts";
import type {ComponentModelV1} from "../👓️reading/🟦️.ts";

/** 🔐️ Holds an optional exact managed reference while checking every selected live source at local-site publication. */
export async function withLocalSiteSourceProofV1<T>(workspace:string,models:readonly ComponentModelV1[],digest:string|undefined,signal:AbortSignal,body:(recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 if(!models.length||typeof body!=="function")throw Error("Selected local-site models required");
 const lock="🌎️hub/Cargo.lock",decode=(bytes:Uint8Array)=>new TextDecoder("utf-8",{fatal:true}).decode(bytes),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
 const read=async(root:string,path:string)=>{signal.throwIfAborted();const base=await realpath(root),file=join(root,path),physical=await realpath(file),distance=relative(base,physical);if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Source escapes checkout");return(await readPhysicalFileV1(file,{maxBytes:8*1024*1024,maxWork:133,chunkBytes:65536,cancelled:()=>signal.aborted,remainingMs:()=>Number.MAX_SAFE_INTEGER,onProgress:()=>{}})).bytes;};
 const checkExact=async(model:ComponentModelV1)=>{await assertComponentCheckoutProvenanceV1(workspace,{sources:model.sources.rows,sourceTreeDigest:model.sources.sourceTreeDigest},signal,"live");await model.recheck();};
 const strict=async()=>{for(const model of models)await checkExact(model);};
 if(digest===undefined){await strict();const result=await body(strict);await strict();return result;}
 if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("Exact managed checkout digest required");
 return withExistingCheckoutSnapshotV1(workspace,join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(digest)),signal,async snapshot=>{
  if(snapshot.digest!==digest)throw Error("Exact managed checkout digest required");
  const ledger=await readCheckoutSnapshotRowsV1(snapshot.root);
  const check=async()=>{
   const reference=await read(snapshot.root,lock),expected=sha(reference),live=await read(workspace,lock),liveDigest=sha(live);
   if(ledger.get(lock)!==expected)throw Error("Held lock differs from checkout ledger");
   for(const model of models){
    const checked=componentSourcesV1(model.sources.rows);
    if(checked.sourceTreeDigest!==model.sources.sourceTreeDigest||checked.sourceTreeDigest!==model.receipt.sourceTreeDigest)throw Error("Exact held model sources required");
    const lockRows=checked.rows.filter(row=>row[0]===lock);
    if(lockRows.length!==1)throw Error("One model lock observation required");
    const modelDigest=lockRows[0]![1];
    if(modelDigest===liveDigest){await checkExact(model);continue;}
    if(modelDigest!==expected)throw Error("Held lock differs from model evidence");
    const other=componentSourcesV1(checked.rows.filter(row=>row[0]!==lock));
    await assertComponentCheckoutProvenanceV1(workspace,{sources:other.rows,sourceTreeDigest:other.sourceTreeDigest},signal,"live");
    const manifest=model.intent.cratePath+"/Cargo.toml",row=other.rows.find(item=>item[0]===manifest);
    if(!row||row[1]===null)throw Error("Selected component manifest evidence required");
    const manifestBytes=await read(workspace,manifest);if(sha(manifestBytes)!==row[1])throw Error("Selected component manifest changed");
    const parsed=runtimeParseTomlV1(decode(manifestBytes)) as {package?:{name?:unknown}},name=parsed.package?.name;
    if(typeof name!=="string"||!name||!cargoLockReachableEquivalentV1(decode(reference),decode(live),name))throw Error("Selected Cargo lock resolution differs");
    await model.recheck();
   }
  };
  await check();const result=await body(check);await check();return result;
 });
}
