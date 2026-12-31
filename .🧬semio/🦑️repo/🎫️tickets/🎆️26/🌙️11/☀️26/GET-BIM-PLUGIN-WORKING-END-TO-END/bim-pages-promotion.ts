import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { assemblePagesAcceptanceBundleV1,readPagesAcceptanceBundleV1 } from "./bim-pages-acceptance-bundle.mjs";
import { installBimPages } from "./pages-install.ts";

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
type Request=Readonly<{root:string;checkout:string;baseline:string;baselinePin:string;review:Pointer;visual:Pointer;apply:boolean;signal:AbortSignal}>;
type VerifyMountedDxf=(sourcePin:string,pointer:Pointer,signal:AbortSignal)=>Promise<unknown>;
type Ports<Report>=Readonly<{
  read(path:string):Promise<Buffer|undefined>;
  verifyMountedDxf:VerifyMountedDxf;
  assemble(inputs:Readonly<Record<Kind,Pointer>>):Promise<Bundle>;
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
  const {root,review,visual,checkout,baseline,baselinePin,signal}=request;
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
  };
  await verifyNative();
  const records={browser:reviewed.browser,visual,speed:reviewed.speed,upgrade:reviewed.upgrade};
  for(const kind of kinds)await readPinned(records[kind]);
  signal.throwIfAborted();
  const bundle=await ports.assemble(records);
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

/** 🛂 Uses the same bundle and transactional installer for rehearsal and actual staged publication. */
export function promoteBimPagesWithVerifiedEvidenceV1(request:Request,verifyMountedDxf:VerifyMountedDxf){
  const {root,signal}=request;
  return promoteReviewedBimPagesV1(request,{
    read:path=>readBimReleaseEvidenceFileV1(path,signal),verifyMountedDxf,
    async assemble(inputs){
      const bundle=await assemblePagesAcceptanceBundleV1(join(root,"bim-acceptance-"+randomBytes(8).toString("hex")+".json"),{
        browser:inputs.browser.path,visual:inputs.visual.path,speed:inputs.speed.path,upgrade:inputs.upgrade.path,
      },signal);
      return {path:bundle.path,sha256:bundle.indexSha256};
    },
    async verifyBundle(bundle){return (await readPagesAcceptanceBundleV1(bundle.path,bundle.sha256,signal)).records;},
    install:input=>installBimPages(input.candidate,input.checkout,input.baseline,input.baselinePin,input.candidatePin,input.apply,signal,
      {path:input.bundle.path,sha256:input.bundle.sha256,build:{path:input.build.path,sha256:input.build.pin}}),
  });
}

async function main(args:string[]){
  const [reviewPath,reviewPin,visualPath,visualPin,mode,...extra]=args;
  assert.ok(reviewPath&&reviewPin&&visualPath&&visualPin&&(mode==="--check"||mode==="--apply")&&extra.length===0,
    "Provide pending review path and pin, completed visual verdict path and pin, and --check or --apply");
  const root=join(import.meta.dirname,"🗑️generated"),baseline=join(root,"pages-resume-baseline-1229.json");
  const baselinePin="f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a";
  const checkout="/Users/ueli/Documents/bim.semio-tech.com";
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
