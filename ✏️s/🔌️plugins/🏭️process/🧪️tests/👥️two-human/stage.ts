import {mkdir,mkdtemp,lstat,realpath} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {randomBytes} from "node:crypto";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {requireIssuedResourceControlInvocationV1,withScriptInvocationSignalV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {readPhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {DevLocalHubScript,type RetainedDevHubSessionV1} from "../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts";
import {requireRetainedHubChildCustodyV1,type RetainedHubChildCustodyV1} from "../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🟦️.ts";
import {requireRetainedProcessRuntimeEntryV1,verifyRetainedProcessRuntimeOverlayV1} from "../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🔍️runtime/🟦️.ts";
import {withProcessMatrixRendererSessionV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🎭️matrix-renderer/📡️transport/🏠️parent.ts";
import {trustedBootstrapCurrent} from "../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";
import {trustedBootstrapReadCurrentBundle} from "../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import {assembleLocalProcessConformanceV1,type ProcessConformanceCaseV1} from "./conformance";
import {verifyProcessReceiptV1,type ProcessReceiptContextV1} from "./receipt";
import contract from "./stage-contract.json" with {type:"json"};

const witnessRoot="✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/";
const witnesses={edit:"process-two-peer-edit.ts","cross-undo":"process-two-peer-cross-undo.ts",concurrent:"process-two-peer-journeys.ts",reconnect:"process-two-peer-journeys.ts"} as const;
type Journey=keyof typeof witnesses;type Locale="en"|"de";
/** 🧭 One fixed local Process journey and its typed browser arguments. */
export type ProcessCasePlanV1=Readonly<{journey:Journey;locale:Locale;tag:string;args:readonly string[]}>;
function loopback(value:string):string{const url=new URL(value);if(url.protocol!=="http:"||url.hostname!=="127.0.0.1"||!url.port||url.username||url.password||url.pathname!=="/"||url.search||url.hash||url.origin!==value)throw Error("Exact local loopback origin required");return value;}
/** 🛡️ Requires the held helper to consume the already supervised joined listener. */
export function requireRetainedBrowserOwnerV1(browser:Record<string,unknown>):void{
 if(browser.TWO_HUMAN_RETAINED_ROOTS_CONTRACT_V1!==1||typeof browser.runRetainedTwoHumanCliV1!=="function")throw Error("Held source retained browser owner required");
 if(browser.TWO_HUMAN_RETAINED_JOINED_SESSION_CONTRACT_V1!==1)throw Error("Retained joined browser session required");
}
/** 🗂️ Plans precisely the four Process collaboration journeys in both supported languages. */
export function planProcessCasesV1(hub:string,serve:string,output:string,capability:string):readonly ProcessCasePlanV1[]{
 loopback(hub);loopback(serve);if(!isAbsolute(output)||!isAbsolute(capability))throw Error("Absolute local Process artifacts and capability required");
 return (contract.journeys as Journey[]).flatMap(journey=>(contract.locales as Locale[]).map(locale=>{const tag=journey+"-"+locale;return Object.freeze({journey,locale,tag,args:Object.freeze(["--hub",hub,"--serve",serve,"--journey",journey,"--locale",locale,"--kinds","3d.process","--tag",tag,"--out",output,"--admin-capability",capability,"--edit-witness-module",witnessRoot+witnesses[journey]])});}));
}
function publication(session:RetainedDevHubSessionV1,control:ResourceLeaseControl){
 checkResourceLeaseControl(control);const current=trustedBootstrapCurrent(session.directory),expected=session.publication;
 if(!current||current.profileId!==session.catalogProfileId||current.sourceCutDigest!==session.sourceDigest||current.currentSha256!==expected.pointerSha256||current.generationId!==expected.generation||current.bundleSha256!==expected.bundleSha256)throw Error("Exact retained Process publication required");
 const bundle=trustedBootstrapReadCurrentBundle(current,()=>{checkResourceLeaseControl(control);}),rows=bundle.packages.filter((row:any)=>row.pluginId==="process"&&row.packageId==="semio:process");
 if(rows.length!==1||typeof rows[0].component?.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(rows[0].component.sha256))throw Error("Exact published Process component required");
 return {pointer:{sourceCutDigest:session.sourceDigest,profileId:current.profileId,generationId:current.generationId,bundleSha256:current.bundleSha256},generation:current.generationId,bundleSha256:current.bundleSha256,processComponentSha256:rows[0].component.sha256};
}
async function readReport(path:string,control:ResourceLeaseControl){
 const deadline=performance.now()+contract.readBudgetMilliseconds,remaining=()=>Math.min(checkResourceLeaseControl(control)??contract.readBudgetMilliseconds,deadline-performance.now());
 return readPhysicalFileV1(path,{maxBytes:contract.maxReportBytes,maxWork:1024,chunkBytes:65536,cancelled:()=>control.signal.aborted,remainingMs:remaining,onProgress:()=>{checkResourceLeaseControl(control);}});
}
/** 🧪 Runs and verifies each case while the real session and issued control remain held. */
async function runProcessCasesV1(session:RetainedDevHubSessionV1,control:ResourceLeaseControl,invocation:ScriptInvocation,hub:string,serve:string,output:string,browser:{runRetainedTwoHumanCliV1:(invocation:ScriptInvocation,custody:RetainedHubChildCustodyV1,output:string,args:readonly string[],joined:Readonly<{origin:string;signal:AbortSignal}>)=>Promise<void>},custody:RetainedHubChildCustodyV1,rendererSignal:AbortSignal):Promise<ProcessConformanceCaseV1[]>{
 const cases:ProcessConformanceCaseV1[]=[];
 await withScriptInvocationSignalV1(invocation,AbortSignal.any([control.signal,rendererSignal]),async current=>{
  for(const row of planProcessCasesV1(hub,serve,output,session.capabilityPath)){
   rendererSignal.throwIfAborted();checkResourceLeaseControl(control);requireRetainedHubChildCustodyV1(custody,current);publication(session,control);
   await browser.runRetainedTwoHumanCliV1(current,custody,output,row.args,{origin:serve,signal:rendererSignal});rendererSignal.throwIfAborted();
   const result=await readReport(join(output,row.tag,"report.json"),control);
   try{const parsed=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(result.bytes));const expected:ProcessReceiptContextV1={hub,serve:serve+"/",tag:row.tag,journey:row.journey,locale:row.locale};if(!verifyProcessReceiptV1(parsed,expected))throw Error("Process browser receipt refused: "+row.tag);cases.push({journey:row.journey,locale:row.locale,reportSha256:result.claim.sha256});}
   finally{result.bytes.fill(0);}
   rendererSignal.throwIfAborted();publication(session,control);
  }
 });
 return cases;
}

/** 📁️ Opens the issued matrix artifact area on both new and existing checkouts. */
export async function openProcessMatrixArtifactsV1(workspace:string,directory:string):Promise<string>{
 const section=relative(workspace,directory);
 if(!section||section===".."||section.startsWith(".."+sep)||isAbsolute(section))throw Error("Process artifacts must be inside the issued workspace");
 const physical=join(await realpath(workspace),section);
 if(await realpath(dirname(directory))!==dirname(physical))throw Error("Physical Process artifact parent required");
 try{await mkdir(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
 const info=await lstat(directory);
 if(!info.isDirectory()||info.isSymbolicLink()||await realpath(directory)!==physical)throw Error("Physical Process artifact directory required");
 return physical;
}

/** 🤝️ Runs all eight verified Process journeys inside one genuine retained local Hub session. */
export async function runRetainedProcessAcceptanceV1(owner:DevLocalHubScript,invocation:ScriptInvocation,input:Readonly<{hub:string;serve?:string;sourceDigest:string;artifactDirectory:string}>,custody:RetainedHubChildCustodyV1){
 const retainedSession=DevLocalHubScript.prototype.withRetainedSession;
 if(!(owner instanceof DevLocalHubScript)||typeof retainedSession!=="function"||owner.withRetainedSession!==retainedSession)throw Error("Actual retained Hub owner required");
 const hub=loopback(input.hub);if(input.serve!==undefined)loopback(input.serve);if(!/^[a-f0-9]{64}$/u.test(input.sourceDigest)||!isAbsolute(input.artifactDirectory))throw Error("Exact source and absolute artifact directory required");
 const held=requireRetainedHubChildCustodyV1(custody,invocation);if(held.digest!==input.sourceDigest)throw Error("Exact retained Process child source required");
 const root=await openProcessMatrixArtifactsV1(held.workspace,input.artifactDirectory),source=await realpath(held.sourceRoot),relativeOutput=relative(source,root);if(relativeOutput===""||relativeOutput!==".."&&!relativeOutput.startsWith(".."+sep)&&!isAbsolute(relativeOutput))throw Error("Process artifacts must be outside retained source");if(join(root,"process-matrix-XXXXXX","cross-undo-de","report.json").length>256)throw Error("Process artifact path exceeds limit");
 await verifyRetainedProcessRuntimeOverlayV1(invocation,custody);const browser=await import(pathToFileURL(await requireRetainedProcessRuntimeEntryV1(invocation,custody,"browser")).href);requireRetainedBrowserOwnerV1(browser);
 const output=await mkdtemp(join(root,"process-matrix-"));
 const result=await owner.withRetainedSession([hub,"--packages",contract.packages,"--source-cut="+input.sourceDigest],async(session,control)=>{
  requireIssuedResourceControlInvocationV1(control,invocation);requireRetainedHubChildCustodyV1(custody,invocation);if(session.origin!==hub||session.sourceDigest!==input.sourceDigest||await realpath(session.sourceRoot)!==source)throw Error("Exact retained Process session required");
  const published=publication(session,control);
  const cases=await withProcessMatrixRendererSessionV1(invocation,control,custody,hub,randomBytes(16).toString("hex"),async(identity,signal)=>{
   if(identity.sourceDigest!==session.sourceDigest)throw Error("Exact retained renderer source required");const serve=loopback("http://127.0.0.1:"+identity.port);if(input.serve!==undefined&&input.serve!==serve)throw Error("Exact retained renderer listener required");
   const cases=await runProcessCasesV1(session,control,invocation,hub,serve,output,browser,custody,signal);signal.throwIfAborted();await verifyRetainedProcessRuntimeOverlayV1(invocation,custody);signal.throwIfAborted();return cases;
  });
  return {session,published,cases};
 });
 const evidence=assembleLocalProcessConformanceV1(result.session,result.published,result.cases,randomBytes(16).toString("hex"),"local");
 return Object.freeze({authentication:"none-local" as const,output,evidence});
}
