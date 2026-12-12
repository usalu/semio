import {join,resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
const workspace=process.cwd(),load=(path:string)=>import(pathToFileURL(join(workspace,path)).href);
const routing=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {BundleScript,ScriptRouter,runScriptMain,receiveScriptProcessInvocation,createIssuedResourceControlV1}=routing;
const CUT="5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32",SOURCE="/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2",COMPONENT="97e3a50642a38ee5c3c4f60660eccf80dc07dc22778ba5ea13ce536bcd914ac9",BRIDGE="f0c8eecd6af761d317b3ef91eceb36d1329776d40c84a16a00a5d6e3e29c23b8",PROVENANCE="4591ee5936165d112a0c73ce3940dee00bfaae8d8adbfb7213bdb76b16d8c59f";
class Guest extends BundleScript{async run(args:string[]){
 if(args.length||resolve(this.repoRoot)!==workspace)throw Error("Exact owned guest invocation required");
 const control=createIssuedResourceControlV1(this.invocation,"bim:retained-guest",240000),ticket=import.meta.dirname;
 const acceptance=await import("./bim-acceptance-runner.mjs"),snapshots=await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),storage=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),artifacts=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts"),processApi=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts");
 const provenance=await readFile(join(ticket,"🗑️generated/bim-5f47-original-provenance.json"));if(createHash("sha256").update(provenance).digest("hex")!==PROVENANCE)throw Error("Original provenance changed");const native=JSON.parse(provenance.toString()),pins=new Map<string,string>(JSON.parse(await readFile(join(ticket,"bim-browser-export-pins.json"),"utf8")));
 acceptance.verifyBimCompilerArtifactV1(native,COMPONENT);
 await acceptance.withAcceptanceSourceCutV1(workspace,SOURCE,CUT,control.signal,snapshots.withExistingCheckoutSnapshotV1,async()=>{
  await acceptance.verifySourceDigestsV1(SOURCE,acceptance.provenanceInputsV1(native,SOURCE,[...pins.keys()]),pins);
  const module=await acceptance.publicationModuleV1(workspace,{"--publication":"source-cut","--source-cut":CUT}),vendor=join(module,"../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim");
  const requests=[{version:1,path:module,owner:"🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser",maximumBytes:536870912,maximumFiles:128},{version:1,path:vendor,owner:"browser-support:preview2",maximumBytes:16777216,maximumFiles:128}];
  const answer=await storage.withExistingRepositoryCacheStoreV1(workspace,"products",this.invocation,control,async(store:any,phase:any)=>{
   const consume=async(at:number,scope:any[]):Promise<string>=>{if(at===requests.length){const output=await processApi.captureOwnedCommandV1("repo",["tools","exec","--light","node","--","--experimental-wasm-jspi","--experimental-transform-types","--v8-pool-size=1",join(ticket,"bim-local-guest.mjs"),SOURCE,module,COMPONENT,BRIDGE],workspace,{control:scope[scope.length-1].control,output:{maximumBytes:131072,maximumLines:1024}});for(const row of scope)await row.recheck();return output;}
    return artifacts.withRepositoryArtifactV1({workspace,invocation:this.invocation,storage:store.storage,control:store.control,phaseControl:scope.length?scope[scope.length-1].control:phase,request:requests[at]},(reader:any)=>artifacts.withRepositoryArtifactTaskV1(reader,this.invocation,(row:any)=>consume(at+1,[...scope,row])));};
   return consume(0,[]);
  });
  if(answer===undefined)throw Error("Existing products store required");const lines=answer.split("\n").filter((line:string)=>line.includes("\"kind\":\"bim-local-guest-result\""));if(lines.length!==1)throw Error("One completed local guest result required");const result=JSON.parse(lines[0]);if(result.componentSha256!==COMPONENT||result.bridgeSha256!==BRIDGE)throw Error("Guest result identity mismatch");console.log(JSON.stringify({...result,sourceDigest:CUT,provenanceSha256:PROVENANCE}));
 });
}}
const router=new ScriptRouter(import.meta.dirname).register("guest",Guest);
if(import.meta.main)await receiveScriptProcessInvocation(process.env,(invocation:any)=>runScriptMain(router,{invocation}));
