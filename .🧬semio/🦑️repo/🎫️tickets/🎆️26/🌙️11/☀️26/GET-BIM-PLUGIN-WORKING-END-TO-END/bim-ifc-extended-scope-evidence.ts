import assert from "node:assert/strict";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { readVerifiedIfcScopeEvidenceV1, type IfcScopeRuntimeV1 } from "./bim-ifc-scope-evidence.ts";
import { checkIfcLturnResultsV1, ifcLturnScopeFilesV1 } from "./bim-ifc-lturn-proof.ts";
import { checkIfcStoreyResultsV1, ifcStoreyScopeFilesV1 } from "./bim-ifc-storey-proof.ts";

import { bimCombinedScheduleReviewPinV1 } from "./bim-final-source.ts";

export const extendedIfcReviewPinV1 = bimCombinedScheduleReviewPinV1;
const digest = /^[a-f0-9]{64}$/u;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Pointer = Readonly<{path:string;pin:string}>;
type Identity = Readonly<{root:string;sourcePin:string;candidatePin:string;buildPin:string;reviewPin:string;runtime:IfcScopeRuntimeV1;signal:AbortSignal}>;
type Proofs = Readonly<{original:Pointer;lturn:Pointer;storey:Pointer}>;
type Read = (path:string)=>Promise<Uint8Array|undefined>;
const parsed = (bytes:Uint8Array):Record<string,any> => { const x=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)); assert.ok(x && typeof x==="object" && !Array.isArray(x)); return x; };
const identity = (x:Identity) => ({sourcePin:x.sourcePin,candidatePin:x.candidatePin,buildPin:x.buildPin,reviewPin:x.reviewPin,runtime:x.runtime});
/** \u{1f511} Identifies a checkpoint for the verified source, build, candidate and guarded runtime. */
export function extendedIfcScopeEvidencePathV1(input:Identity) {
 assert.ok(isAbsolute(input.root) && resolve(input.root)===input.root && input.reviewPin===extendedIfcReviewPinV1);
 assert.ok([input.sourcePin,input.candidatePin,input.buildPin,...Object.values(input.runtime)].every(x=>typeof x==="string" && digest.test(x)));
 return join(input.root,"ifc-extended-proof-"+sha(Buffer.from(JSON.stringify(identity(input)))).slice(0,24)+".json");
}
async function verify(input:Identity, proofs:Proofs, read:Read) {
 const {root,signal,runtime}=input;
 const required=async (path:string)=>{signal.throwIfAborted();const b=await read(path);signal.throwIfAborted();assert.ok(b,"Missing extended IFC evidence: "+basename(path));return b;};
 const prior=await readVerifiedIfcScopeEvidenceV1(input,read,{expectedRuntime:runtime});
 assert.ok(prior && proofs?.original && prior.path===proofs.original.path && prior.pin===proofs.original.pin,"Original IFC checkpoint differs");
 const {browserSuiteIdentityV1}=await import("./bim-browser-suite.mjs");
 const standard=(await browserSuiteIdentityV1({signal,profile:"standard"})).manifest.files;
 for(const role of ["lturn","storey"] as const){
  const name="ifc-"+role,pointer=proofs[role],folder=pointer && dirname(pointer.path);
  assert.ok(pointer && typeof pointer.path==="string" && digest.test(pointer.pin) && resolve(pointer.path)===pointer.path && dirname(folder)===root && basename(folder).startsWith("acceptance-") && basename(pointer.path)===name+"-scoped-proof.json","Expected exact "+name+" proof pointer");
  const bytes=await required(pointer.path);assert.equal(sha(bytes),pointer.pin);const proof=parsed(bytes);
  assert.equal(proof.schema,"bim-"+name+"-scoped-proof/v1");
  for(const field of ["sourcePin","candidatePin","buildPin"] as const)assert.equal(proof[field],input[field]);
  for(const field of ["sourceCut","componentSha256","releaseSha256"] as const)assert.equal(proof[field],runtime[field]);
  assert.ok([proof.scopeInputsSha256,proof.browserResultSha256].every(x=>typeof x==="string" && digest.test(x)));
  const [suiteBytes,browserBytes,candidateBytes]=await Promise.all([required(join(folder,"pages-browser-suite.json")),required(join(folder,name,name+"-result.json")),required(join(folder,"candidate.json"))]);
  assert.equal(sha(suiteBytes),proof.scopeInputsSha256);assert.equal(sha(browserBytes),proof.browserResultSha256);
  const paths=role==="lturn"?ifcLturnScopeFilesV1:ifcStoreyScopeFilesV1;
  const authored=await Promise.all(paths.map(async path=>{const b=await required(join(import.meta.dirname,path));return {path,size:b.length,sha256:sha(b)};}));
  const suite=parsed(suiteBytes);assert.deepEqual(suite,{version:1,files:[...standard,...authored]},"Scoped producer inputs differ");assert.deepEqual(proof.inputs,suite.files);
  const candidate=parsed(candidateBytes);assert.equal(candidate.receiptSha256,input.candidatePin);assert.ok(typeof candidate.release==="string" && sha(Buffer.from(candidate.release))===runtime.releaseSha256);
  const browser=parsed(browserBytes);assert.equal(browser.component,runtime.componentSha256);assert.deepEqual(browser.results,proof.results);
  if(role==="lturn") {const rows=checkIfcLturnResultsV1(browser.results);assert.ok(rows.every(row=>Object.keys(row).sort().join(",")==="id,language,stairs,unit"));}
  else assert.deepEqual(checkIfcStoreyResultsV1(browser.results),browser.results);
 }
}
/** \u{1f4d6} Revalidates the original and extended candidate-bound IFC evidence. */
export async function readExtendedIfcScopeEvidenceV1(input:Identity,read:Read,options:{allowMissing?:boolean}={}) {
 const path=extendedIfcScopeEvidencePathV1(input);input.signal.throwIfAborted();const bytes=await read(path);input.signal.throwIfAborted();if(!bytes && options.allowMissing)return undefined;assert.ok(bytes,"Missing extended IFC checkpoint");const x=parsed(bytes);
 assert.equal(x.schema,"bim-ifc-extended-scope-evidence/v1");assert.deepEqual(x.identity,identity(input));await verify(input,x.proofs,read);return {path,pin:sha(bytes)};
}
/** \u{1f4ee} Publishes a separate extended checkpoint after all nine mounted scopes verify. */
export async function publishExtendedIfcScopeEvidenceV1(input:Identity,proofs:Proofs,read:Read) {
 const path=extendedIfcScopeEvidencePathV1(input);await verify(input,proofs,read);
 try{return {path,pin:await publishBimCandidateReceiptV1(path,{schema:"bim-ifc-extended-scope-evidence/v1",identity:identity(input),proofs},input.signal)};}
 catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;const current=await readExtendedIfcScopeEvidenceV1(input,read);assert.ok(current);return current;}
}
