import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,realpath,rm} from "node:fs/promises";
import {dirname,join,relative,sep} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [mode,languageArg,...positionals]=process.argv.slice(2);
const [jobsFlag,jobsValue]=positionals[0]==="--jobs"?positionals.splice(0,2):[];
const [cutFlag,cutRoot,cutDigest,...extra]=positionals;
if(mode===undefined||mode==="--help"){
 console.log("Usage: repo tools exec --light bun -- <ticket>/private-frozen-release.ts --plan|--preflight|--prepare|--hold|--check|--run --language=en|de [--jobs N] [--resume-cut ROOT SHA256]");
 process.exit(0);
}
if(!["--plan","--preflight","--prepare","--hold","--check","--run"].includes(mode)|| (["--hold","--check"].includes(mode)&&cutFlag===undefined)||!["--language=en","--language=de"].includes(languageArg??"")||extra.length
 || (mode==="--preflight"&&(jobsFlag!==undefined||cutFlag!==undefined))
 || (jobsFlag!==undefined&&(jobsFlag!=="--jobs"||!/^([1-9][0-9]*)$/u.test(jobsValue??"")||!Number.isSafeInteger(Number(jobsValue))))
 || (cutFlag!==undefined&&(mode==="--prepare"||cutFlag!=="--resume-cut"||!cutRoot||!/^[a-f0-9]{64}$/u.test(cutDigest??""))))
 throw Error("Choose a mode, one language, and an optional job limit and retained cut digest");
const replay=cutFlag===undefined?undefined:{root:cutRoot!,digest:cutDigest!};

const workspace=await realpath(process.cwd());
const ticket=await realpath(dirname(fileURLToPath(import.meta.url)));
const ticketPath=relative(workspace,ticket).split(sep);
if(ticketPath[0]!==".🧬semio"||ticketPath[1]!=="🦑️repo"||ticketPath[2]!=="🎫️tickets")throw Error("Run the private release proof from the original repo checkout");
const generated=join(ticket,"🗑️generated");
await mkdir(generated,{recursive:true});
if(await realpath(generated)!==generated)throw Error("Physical ticket generated directory required");
const scratch=await mkdtemp(join(generated,"fq-"));
const destination=join(scratch,"release");
const language=languageArg!.slice("--language=".length);
Object.assign(process.env,{SEMIO_BUILD_TOOL:"semio",SEMIO_BUILD_MODE:"release",SEMIO_FLEET_FETCH:"off",SEMIO_REPO_INSTALL_SOURCE:"live",SEMIO_LANGUAGE:language});

const moduleAt=(...path:string[])=>pathToFileURL(join(workspace,...path)).href;

async function keepSourcePinned(signal:AbortSignal,publish:(elapsedMs:number)=>Promise<void>){
 await new Promise<void>((resolve,reject)=>{
  const started=performance.now();
  const cleanup=()=>{
   clearInterval(heartbeat);
   process.stdin.off("end",end);
   signal.removeEventListener("abort",abort);
   process.stdin.pause();
  };
  const fail=(error:unknown)=>{cleanup();reject(error);};
  const end=()=>{cleanup();resolve();};
  const abort=()=>fail(signal.reason);
  const heartbeat=setInterval(()=>void publish(Math.round(performance.now()-started)).catch(fail),45_000);
  process.stdin.once("end",end);
  signal.addEventListener("abort",abort,{once:true});
  if(signal.aborted)abort();else process.stdin.resume();
 });
}

const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp";
const routing="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
let retained=false;
try{
 if(jobsValue!==undefined){
  const {cargoJobserverInheritedV1}=await import(moduleAt("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🌱️growth/🟦️.ts"));
  if(cargoJobserverInheritedV1(process.env))throw Error("A private --jobs limit requires a fresh owned Cargo pool");
  process.env.CARGO_BUILD_JOBS=jobsValue;
 }
 const [{createBuildBootstrapCapabilitiesV1},{createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope},
  {runNativeRepoRecoveryV1},{buildFrozenRepoReleaseV1,checkFrozenRepoReleaseV1,prepareFrozenRepoReleaseCutV1,repoReleasePlacementV1,withReleaseLeaseNamespaceV1},{nativeRepoExecutableEvidenceV1,verifyNativeReleaseReceiptV1}]=await Promise.all([
  import(moduleAt(library,"🏗️build/📥️caller/📤️child/🟦️.ts")),import(moduleAt(routing)),
  import(moduleAt(library,"🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts")),import(moduleAt(owner,"🔨️build/📦️release/🟦️.ts")),
  import(moduleAt(owner,"📥️installation/✅️verification/🟨️.mjs")),
 ]);
 const args=["run","repo-mcp:build:release"],capabilities=await createBuildBootstrapCapabilitiesV1(workspace,["repo",...args],process.env);
 const policy={version:1,owner:"qualification:private-frozen-release",maximumElapsedMilliseconds:0};
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"qualification:private-frozen-release",0);
  const selected=repoReleasePlacementV1(workspace,original,control,destination),canonical=repoReleasePlacementV1(workspace,original,control);
  if(dirname(selected.binary)!==destination||selected.binary===canonical.binary)throw Error("Private release destination was not honored");
  const routed=await runNativeRepoRecoveryV1(workspace,args,original,control,{build:async context=>{
   const stay=async(cut:{root:string;digest:string;files:number;bytes:number})=>{
    console.log(JSON.stringify({kind:"semio-private-frozen-cut",retained:cut.root,sha256:cut.digest,files:cut.files,bytes:cut.bytes,holder:process.pid}));
    Bun.gc(true);
    await keepSourcePinned(context.control.signal,async elapsedMs=>{
     await context.control.publish({resource:cut.root,mode:"shared",elapsedMs});
    });
   };
   if(mode==="--plan"||mode==="--hold"){
    if(replay){
     const {withExistingCheckoutSnapshotV1}=await import(moduleAt("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
     await withExistingCheckoutSnapshotV1(workspace,replay.root,control.signal,async cut=>{
      if(cut.digest!==replay.digest)throw Error("Frozen release replay requires its exact source digest");
      if(mode==="--hold")await stay(cut);
     });
    }
    if(mode==="--hold")return;
    console.log(JSON.stringify({kind:"semio-private-frozen-release-plan",destination,canonical:dirname(canonical.binary),route:args,jobs:jobsValue===undefined?undefined:Number(jobsValue),replay,buildStarted:false}));
    return;
   }
   const input={workspace:context.repoRoot,invocation:context.invocation,control:context.control,destination};
   if(mode==="--preflight"){
    const {preflightRepositoryCompilerBackingV1}=await import(moduleAt(library,"⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"));
    await withReleaseLeaseNamespaceV1(input.workspace,input.invocation,input.control,()=>preflightRepositoryCompilerBackingV1(input.workspace,input.invocation,input.control));
    console.log(JSON.stringify({kind:"semio-private-frozen-release-preflight",backing:"verified",captureStarted:false}));
    return;
   }
   if(mode==="--prepare"){
    await stay(await prepareFrozenRepoReleaseCutV1(input));
    return;
   }
   if(mode==="--check"){
    if(!replay)throw Error("Exact retained Cargo check requires a prepared source digest");
    await checkFrozenRepoReleaseV1({...input,replay});
    console.log(JSON.stringify({kind:"semio-private-frozen-check",source:replay.digest,targets:["lib","bins"]}));
    return;
   }
   await buildFrozenRepoReleaseV1({...input,...replay?{replay}:{}});
  }});
  if(!routed)throw Error("Private frozen release route did not execute");
  if(mode!=="--run")return;
  const receiptPath=join(destination,"release-source.json"),receiptText=await readFile(receiptPath,"utf8");
  const frontend=nativeRepoExecutableEvidenceV1(selected.binary,()=>{},process.platform);
  const {dispatcher}=verifyNativeReleaseReceiptV1(receiptText,process.platform,frontend.digest,frontend.bytes);
  if(!dispatcher)throw Error("Private frozen release did not contain a dispatcher");
  const dispatcherPath=join(destination,dispatcher.name),proof=nativeRepoExecutableEvidenceV1(dispatcherPath,()=>{},process.platform);
  if(proof.digest!==dispatcher.sha256||proof.bytes!==dispatcher.bytes)throw Error("Private dispatcher differs from its frozen release receipt");
  retained=true;
  console.log(JSON.stringify({kind:"semio-private-frozen-release",destination,frontend:{path:selected.binary,...frontend},
   dispatcher:{path:dispatcherPath,...proof},receipt:{path:receiptPath,sha256:createHash("sha256").update(receiptText).digest("hex")}}));
 });
}finally{
 if(!retained)await rm(scratch,{recursive:true,force:true});
}
