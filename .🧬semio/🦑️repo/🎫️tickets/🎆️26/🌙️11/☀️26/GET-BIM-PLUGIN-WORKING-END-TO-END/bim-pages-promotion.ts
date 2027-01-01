import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { assemblePagesAcceptanceBundleV1,readPagesAcceptanceBundleV1 } from "./bim-pages-acceptance-bundle.mjs";
import { installBimPages } from "./pages-install.ts";
import { bimIfcGeometryFinalSourceNameV1, bimCombinedScheduleIntentV1, bimCombinedScheduleReviewPinV1, selectBimFinalSourceV1, type BimCombinedScheduleIntentV1 } from "./bim-final-source.ts";
import { verifyPagesSuiteEvidenceV1 } from "./bim-pages-visual-verdict.mjs";
import type { IfcScopeRuntimeV1 } from "./bim-ifc-scope-evidence.ts";

import { bimPagesDestinationV1 } from "./bim-pages-destination.ts";

const digest=/^[a-f0-9]{64}$/u;
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const kinds=["browser","visual","speed","upgrade"] as const;
type Kind=typeof kinds[number];
type Pointer=Readonly<{path:string;pin:string}>;
type Bundle=Readonly<{path:string;sha256:string}>;
type Pending=Readonly<{
  schema:string;candidate:string;candidatePin:string;build:Pointer;baseline:string;baselinePin:string;checkout:string;
  browser:Pointer;speed:Pointer;upgrade:Pointer;sourcePin:string;mountedDxf:Pointer;
}>;
type Request=Readonly<{root:string;checkout:string;baseline:string;baselinePin:string;review:Pointer;visual:Pointer;apply:boolean;signal:AbortSignal;sourceIntent?:BimCombinedScheduleIntentV1}>;
type VerifyMountedDxf=(sourcePin:string,pointer:Pointer,signal:AbortSignal)=>Promise<unknown>;
type ScopeInput=Readonly<{root:string;sourcePin:string;candidatePin:string;buildPin:string;browser:Pointer;signal:AbortSignal}>;
type EvidenceRead=(path:string)=>Promise<Buffer|undefined>;
type IfcScopeVerifier=(input:ScopeInput,read:EvidenceRead,options:{expectedRuntime:IfcScopeRuntimeV1})=>Promise<unknown>;
export type ScopedRouteVerifierV1=(input:ScopeInput,read:EvidenceRead,options:{expectedRuntime:IfcScopeRuntimeV1})=>Promise<unknown>;
type Ports<Report>=Readonly<{
  read(path:string):Promise<Buffer|undefined>;
  verifyMountedDxf:VerifyMountedDxf;
  verifySourceScope?:(input:Omit<ScopeInput,"root">)=>Promise<unknown>;
  verifyScopedRoute?:ScopedRouteVerifierV1;
  assemble(inputs:Readonly<Record<Kind,Pointer>>,sourcePin:string):Promise<Bundle>;
  verifyBundle(bundle:Bundle):Promise<Readonly<Record<Kind,{path:string;sha256:string}>>>;
  install(input:Readonly<Omit<Pending,"schema"|"browser"|"speed"|"upgrade"|"sourcePin"|"mountedDxf">&{bundle:Bundle;apply:boolean}>):Promise<Report>;
}>;
const contained=(root:string,path:string)=>{
  const child=relative(root,path);
  return Boolean(child)&&!isAbsolute(child)&&child!==".."&&!child.startsWith(".."+sep);
};
function exactPath(root:string,path:string){
  return typeof path==="string"&&isAbsolute(path)&&resolve(path)===path&&contained(root,path);
}

/** 🏁 Checks all independently pinned proof records before allowing a Pages checkout write. */
export async function promoteReviewedBimPagesV1<Report>(request:Request,ports:Ports<Report>){
  const {root,review,visual,checkout,baseline,baselinePin,signal,sourceIntent}=request;
  assert.ok(sourceIntent===undefined||sourceIntent===bimCombinedScheduleIntentV1,"Invalid BIM promotion source intent");
  if(sourceIntent)assert.ok(ports.verifySourceScope&&ports.verifyScopedRoute,"Combined BIM promotion requires source and scoped route verifiers");
  assert.ok(digest.test(baselinePin)&&isAbsolute(checkout)&&exactPath(root,baseline),"Expected the reviewed Pages destination");
  const readPinned=async(pointer:Pointer)=>{
    signal.throwIfAborted();
    assert.ok(pointer&&exactPath(root,pointer.path)&&digest.test(pointer.pin),"Invalid BIM release pointer");
    const bytes=await ports.read(pointer.path);
    assert.ok(bytes&&sha(bytes)===pointer.pin,"BIM release proof differs from its pin");
    return bytes;
  };
  const parse=(bytes:Buffer)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
  const reviewed:Pending=parse(await readPinned(review));
  assert.ok(reviewed.schema==="semio.bim.pages-pending-review/v1"&&reviewed.baseline===baseline&&reviewed.baselinePin===baselinePin&&
    reviewed.checkout===checkout&&exactPath(root,reviewed.candidate)&&dirname(reviewed.candidate)===root&&digest.test(reviewed.candidatePin),
    "Pending BIM review does not belong to the agreed Pages checkout");
  assert.ok(reviewed.build&&exactPath(root,reviewed.build.path)&&digest.test(reviewed.build.pin),"Expected the independently pinned guarded build");
  const verifyNative=async()=>{
    const build=parse(await readPinned(reviewed.build));
    assert.ok(typeof reviewed.sourcePin==="string"&&digest.test(reviewed.sourcePin)&&build?.candidateReceipt===reviewed.sourcePin,
      "Mounted DXF test must use the guarded build source");
    await readPinned(reviewed.mountedDxf);
    await ports.verifyMountedDxf(reviewed.sourcePin,reviewed.mountedDxf,signal);
    const scope={root,sourcePin:reviewed.sourcePin,candidatePin:reviewed.candidatePin,buildPin:reviewed.build.pin,browser:reviewed.browser,signal};
    await ports.verifySourceScope?.({sourcePin:scope.sourcePin,candidatePin:scope.candidatePin,buildPin:scope.buildPin,browser:scope.browser,signal});
    if(sourceIntent){
      const browser=parse(await readPinned(reviewed.browser));
      assert.ok(browser?.schema==="semio.bim.pages-browser-proof/v1"&&browser.candidateSha256===scope.candidatePin,"Combined browser evidence differs from its candidate");
      const {sourceCut,componentSha256,releaseSha256}=browser;
      assert.ok([sourceCut,componentSha256,releaseSha256].every(value=>typeof value==="string"&&digest.test(value)),"Invalid combined browser runtime");
      await ports.verifyScopedRoute!(scope,ports.read,{expectedRuntime:{sourceCut,componentSha256,releaseSha256}});
    }
  };
  await verifyNative();
  const records={browser:reviewed.browser,visual,speed:reviewed.speed,upgrade:reviewed.upgrade};
  for(const kind of kinds)await readPinned(records[kind]);
  signal.throwIfAborted();
  const bundle=await ports.assemble(records,reviewed.sourcePin);
  assert.ok(exactPath(root,bundle.path)&&digest.test(bundle.sha256),"Invalid assembled Pages evidence bundle");
  const indexed=await ports.verifyBundle(bundle);
  for(const kind of kinds)assert.ok(indexed[kind]?.path===records[kind].path&&indexed[kind].sha256===records[kind].pin,
    "The assembled Pages bundle changed its "+kind+" proof");
  signal.throwIfAborted();
  const install={candidate:reviewed.candidate,candidatePin:reviewed.candidatePin,checkout,baseline,baselinePin,build:reviewed.build,bundle};
  const checked=await ports.install({...install,apply:false});
  signal.throwIfAborted();
  if(!request.apply)return {bundle,report:checked};
  await verifyNative();
  signal.throwIfAborted();
  return {bundle,report:await ports.install({...install,apply:true})};
}

/** 🧱 Requires independent geometry evidence only for the exact IFC source receipt. */
export async function verifySelectedBimSourceScopeV1(input:ScopeInput,read:EvidenceRead,verifyIfc?:IfcScopeVerifier,sourceIntent?:BimCombinedScheduleIntentV1):Promise<void>{
  const selected=await selectBimFinalSourceV1(input.root,input.sourcePin,input.signal,read,sourceIntent?{intent:sourceIntent}:undefined),ifcPath=join(input.root,bimIfcGeometryFinalSourceNameV1);
  if(!sourceIntent&&selected.path!==ifcPath){
    const ifc=await read(ifcPath);input.signal.throwIfAborted();
    assert.ok(!ifc||sha(ifc)!==input.sourcePin,"Ambiguous IFC and other BIM source receipts");
    return;
  }
  const verify=verifyIfc??(await import("./bim-ifc-scope-evidence.ts")).readVerifiedIfcScopeEvidenceV1;
  const browser=input.browser;
  assert.ok(browser&&exactPath(input.root,browser.path)&&digest.test(browser.pin),"Expected pinned full IFC browser evidence");
  const bytes=await read(browser.path);input.signal.throwIfAborted();
  assert.ok(bytes&&sha(bytes)===browser.pin,"Full IFC browser evidence differs from its pin");
  const proof=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
  assert.ok(proof?.schema==="semio.bim.pages-browser-proof/v1"&&proof.candidateSha256===input.candidatePin,"Full IFC browser evidence belongs to a different candidate");
  const {sourceCut,componentSha256,releaseSha256}=proof;
  assert.ok([sourceCut,componentSha256,releaseSha256].every(value=>typeof value==="string"&&digest.test(value)),"Invalid full IFC browser runtime");
  const runtime={sourceCut,componentSha256,releaseSha256};
  await verify(input,read,{expectedRuntime:runtime});
  if(sourceIntent){
    const {readExtendedIfcScopeEvidenceV1}=await import("./bim-ifc-extended-scope-evidence.ts");
    await readExtendedIfcScopeEvidenceV1({...input,reviewPin:bimCombinedScheduleReviewPinV1,runtime},read);
  }
  input.signal.throwIfAborted();
}

/** 🛂 Uses the same bundle and transactional installer for rehearsal and actual staged publication. */
export function bimPagesPromotionPortsV1({root,signal,sourceIntent}:Pick<Request,"root"|"signal"|"sourceIntent">,verifyMountedDxf:VerifyMountedDxf,verifyScopedRoute?:ScopedRouteVerifierV1):Ports<Awaited<ReturnType<typeof installBimPages>>>{
  return {
    read:path=>readBimReleaseEvidenceFileV1(path,signal),verifyMountedDxf,verifyScopedRoute,
    verifySourceScope:input=>verifySelectedBimSourceScopeV1({root,...input},path=>readBimReleaseEvidenceFileV1(path,signal),undefined,sourceIntent),
    async assemble(inputs,sourcePin){
      const {profile}=await selectBimFinalSourceV1(root,sourcePin,signal,path=>readBimReleaseEvidenceFileV1(path,signal),sourceIntent?{intent:sourceIntent}:undefined);
      const browser=await readBimReleaseEvidenceFileV1(inputs.browser.path,signal);
      assert.ok(browser&&sha(browser)===inputs.browser.pin,"Browser evidence changed before bundle assembly");
      const proof=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(browser));
      assert.equal(await verifyPagesSuiteEvidenceV1(dirname(inputs.browser.path),proof.suiteSha256,signal),profile,
        "Browser suite profile differs from the guarded BIM source");
      const bundle=await assemblePagesAcceptanceBundleV1(join(root,"bim-acceptance-"+randomBytes(8).toString("hex")+".json"),{
        browser:inputs.browser.path,visual:inputs.visual.path,speed:inputs.speed.path,upgrade:inputs.upgrade.path,
      },signal);
      return {path:bundle.path,sha256:bundle.indexSha256};
    },
    async verifyBundle(bundle){return (await readPagesAcceptanceBundleV1(bundle.path,bundle.sha256,signal)).records;},
    install:input=>installBimPages(input.candidate,input.checkout,input.baseline,input.baselinePin,input.candidatePin,input.apply,signal,
      {path:input.bundle.path,sha256:input.bundle.sha256,build:{path:input.build.path,sha256:input.build.pin}}),
  };
}

/** 🏁 Verifies the pinned release evidence with the guarded Pages installer. */
export function promoteBimPagesWithVerifiedEvidenceV1(request:Request,verifyMountedDxf:VerifyMountedDxf,verifyScopedRoute?:ScopedRouteVerifierV1){
  return promoteReviewedBimPagesV1(request,bimPagesPromotionPortsV1(request,verifyMountedDxf,verifyScopedRoute));
}

async function main(args:string[]){
  const [reviewPath,reviewPin,visualPath,visualPin,mode,...extra]=args;
  assert.ok(reviewPath&&reviewPin&&visualPath&&visualPin&&(mode==="--check"||mode==="--apply")&&extra.length===0,
    "Provide pending review path and pin, completed visual verdict path and pin, and --check or --apply");
  const root=join(import.meta.dirname,"🗑️generated");
  const {baseline,baselinePin,checkout}=bimPagesDestinationV1(root);
  const controller=new AbortController(),{signal}=controller,stop=()=>controller.abort(new Error("BIM Pages promotion interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try{
    const {verifyBimCandidateMountedDxfV1}=await import("./bim-candidate-mounted-dxf.ts");
    const result=await promoteBimPagesWithVerifiedEvidenceV1({root,checkout,baseline,baselinePin,review:{path:reviewPath,pin:reviewPin},
      visual:{path:visualPath,pin:visualPin},apply:mode==="--apply",signal},verifyBimCandidateMountedDxfV1);
    console.log(JSON.stringify(result));
  }finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
if(import.meta.main)await main(process.argv.slice(2));
