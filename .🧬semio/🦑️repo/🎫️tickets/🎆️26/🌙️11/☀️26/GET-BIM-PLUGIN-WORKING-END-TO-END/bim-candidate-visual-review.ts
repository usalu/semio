import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { realpath } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { fileURLToPath } from "node:url";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { publishBimProofV1 } from "./bim-proof-publication.mjs";
import { readSealedBimPagesCandidateV1 } from "./pages-install.ts";
import { assemblePagesVisualVerdictV1 } from "./bim-pages-visual-authoring.mjs";

const generated=resolve(fileURLToPath(new URL("./🗑️generated/",import.meta.url)));
const digest=/^[a-f0-9]{64}$/u,sha=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
type Request=Readonly<{root:string;reviewPath:string;reviewPin:string;approvalsPath:string;approvalsPin:string;signal:AbortSignal;progress?:(message:string)=>void|Promise<void>}>;
const keys=(value:unknown,names:readonly string[])=>Boolean(value&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join("|")===[...names].sort().join("|"));

/** 🖼️ Saves only an explicitly reviewed verdict tied to the exact pending candidate and browser evidence. */
export async function createBimCandidateVisualReviewV1(request:Request):Promise<Readonly<{path:string;pin:string}>>{
 const {root,reviewPath,reviewPin,approvalsPath,approvalsPin,signal}=request;
 assert.ok(isAbsolute(root)&&resolve(root)===root&&await realpath(root)===root,"Physical generated root required");
 const within=(path:unknown)=>{if(typeof path!=="string"||!isAbsolute(path)||resolve(path)!==path)return false;const part=relative(root,path);return Boolean(part)&&part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
 const readPinned=async(path:string,pin:string)=>{
  signal.throwIfAborted();assert.ok(within(path)&&digest.test(pin??""),"Exact generated evidence path and pin required");
  const bytes=await readBimReleaseEvidenceFileV1(path,signal);
  assert.ok(bytes&&sha(bytes)===pin,"Visual review input differs from its pin");
  return bytes;
 };
 const reviewBytes=await readPinned(reviewPath,reviewPin),approvalBytes=await readPinned(approvalsPath,approvalsPin);
 const decode=(bytes:Buffer)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
 const review=decode(reviewBytes),approval=decode(approvalBytes);
 assert.ok(keys(review,["schema","candidate","candidatePin","build","sourcePin","mountedDxf","baseline","baselinePin","checkout","browser","speed","upgrade"])&&review.schema==="semio.bim.pages-pending-review/v1","Exact pending BIM review required");
 const pointer=(value:any)=>keys(value,["path","pin"])&&within(value.path)&&digest.test(value.pin??"");
 assert.ok(within(review.candidate)&&dirname(review.candidate)===root&&digest.test(review.candidatePin??"")&&
  pointer(review.browser)&&pointer(review.build)&&pointer(review.mountedDxf)&&pointer(review.speed)&&pointer(review.upgrade)&&
  within(review.baseline)&&digest.test(review.baselinePin??"")&&digest.test(review.sourcePin??"")&&
  typeof review.checkout==="string"&&isAbsolute(review.checkout)&&resolve(review.checkout)===review.checkout,"Invalid pending BIM review identity");
 assert.ok(keys(approval,["reviewer","approvals"])&&typeof approval.reviewer==="string"&&Array.isArray(approval.approvals),"Explicit reviewer and approvals required");
 await request.progress?.("Checking candidate and reviewed screenshots");
 const browserBytes=await readPinned(review.browser.path,review.browser.pin);
 await readSealedBimPagesCandidateV1(review.candidate,review.candidatePin,signal);
 const assemble=()=>assemblePagesVisualVerdictV1({evidenceDir:dirname(review.browser.path),candidateSha256:review.candidatePin,browserProofBytes:browserBytes,reviewer:approval.reviewer,approvals:approval.approvals,signal});
 const verdict=await assemble(),expected=Buffer.from(JSON.stringify(verdict,null,2)+"\n"),pin=sha(expected);
 const key=sha(Buffer.from(JSON.stringify([reviewPin,approvalsPin]))).slice(0,24),path=join(root,"bim-visual-verdict-"+key+".json");
 const recheck=async()=>{
  await request.progress?.("Rechecking visual evidence");
  await readPinned(reviewPath,reviewPin);await readPinned(approvalsPath,approvalsPin);await readPinned(review.browser.path,review.browser.pin);
  await readSealedBimPagesCandidateV1(review.candidate,review.candidatePin,signal);
  assert.deepEqual(Buffer.from(JSON.stringify(await assemble(),null,2)+"\n"),expected,"Visual evidence changed during review publication");
 };
 await request.progress?.("Saving pinned visual verdict");
 let withdraw:(()=>Promise<void>)|undefined;
 try {
  const existing=await readBimReleaseEvidenceFileV1(path,signal);
  if(existing){assert.deepEqual(existing,expected,"Existing visual verdict differs from reviewed inputs");await recheck();}
  else{
   try{withdraw=await publishBimProofV1(path,expected,recheck,signal);}
   catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;const current=await readBimReleaseEvidenceFileV1(path,signal);assert.deepEqual(current,expected,"Concurrent visual verdict differs");await recheck();}
  }
  const final=await readPinned(path,pin);assert.deepEqual(final,expected,"Published visual verdict changed");
  signal.throwIfAborted();return {path,pin};
 }catch(error){if(withdraw)await withdraw();throw error;}
}

async function main(args:string[]){
 const [reviewPath,reviewPin,approvalsPath,approvalsPin,extra]=args;
 assert.ok(reviewPath&&reviewPin&&approvalsPath&&approvalsPin&&!extra,"Usage: bim-candidate-visual-review.ts REVIEW_PATH REVIEW_PIN APPROVALS_PATH APPROVALS_PIN");
 const controller=new AbortController(),stop=()=>controller.abort(new Error("Visual review cancelled"));
 process.once("SIGINT",stop);process.once("SIGTERM",stop);
 try{console.log(JSON.stringify(await createBimCandidateVisualReviewV1({root:generated,reviewPath,reviewPin,approvalsPath,approvalsPin,signal:controller.signal,progress:message=>{process.stderr.write(message+"\n");}})));}
 finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
if(import.meta.main)await main(process.argv.slice(2));
