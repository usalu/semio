import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { bimArtifactReceiptPathsV1,bimPageStartProducerPinV1,assertBimPageStartHtmlV1 } from "./bim-candidate-artifacts.ts";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { withBimCandidatePlannedRuntimeV1 } from "./bim-candidate-planned-runtime.ts";
import { withBimPrivateBuildRuntimeV1 } from "./bim-private-build-runtime.ts";
import { lstat,mkdtemp,readFile,realpath,rm } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { fileURLToPath } from "node:url";
import { assertGuardedBimComponentReceiptV1, readGuardedBimBuildV1 } from "./bim-compiled-component.ts";
import { requireStoreReceiptV1,verifyStoreReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";

const digest=/^[a-f0-9]{64}$/u, sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const finisher=fileURLToPath(new URL("./site/finish-1228.mjs",import.meta.url));
const variant="bim",owner="os-dev:bim:react";
type RawReceipt=Readonly<{schema:"semio.browser-raw-export.v1";product:string;owner:string;source:string;output:string;files:readonly Readonly<{path:string;size:number;sha256:string}>[]}>;
type Boundary=Readonly<{workspace:string;source:string;output:string}>;

function inside(root:string,path:string):boolean{
  const suffix=relative(root,path);
  return Boolean(suffix)&&suffix!==".."&&!suffix.startsWith(".."+sep)&&!isAbsolute(suffix);
}

/** 🔏️ Binds the issued export to the specific quarantined BIM product and exact destination. */
export function bindBimRawExportV1(receipt:RawReceipt,boundary:Boundary){
  assert.ok(receipt.schema==="semio.browser-raw-export.v1"&&receipt.product===variant&&receipt.owner===owner,
    "The raw export belongs to a different browser product");
  assert.ok(receipt.source===boundary.source&&receipt.output===boundary.output&&
    inside(boundary.workspace,receipt.source)&&inside(boundary.workspace,receipt.output)&&
    relative(receipt.source,receipt.output)!==""&&!inside(receipt.source,receipt.output)&&!inside(receipt.output,receipt.source),
    "The raw export does not identify this quarantined BIM product");
  return receipt.files.map(({path,size,sha256})=>({path,bytes:size,sha256}));
}

/** 📦 Requires the native Vite product to match the receipt issued by this release build. */
export async function verifyBimRawStoreV1(workspace:string,source:string,value:unknown,signal:AbortSignal){
  signal.throwIfAborted();
  const receipt=requireStoreReceiptV1(value);
  assert.ok(receipt.project==="@semio-tech/framework-os-dev"&&receipt.target==="build-bim-react-release","Store receipt belongs to a different BIM release target");
  assert.ok(inside(workspace,source)&&await realpath(source)===source,"Expected a physical browser product inside the build workspace");
  const path=relative(workspace,source).split(sep).join("/");
  const entry=receipt.entries.find(row=>row.store===undefined&&row.path===path&&row.kind==="directory");
  assert.ok(entry,"The build receipt does not identify the recorded browser product");
  const verdict=await verifyStoreReceiptV1(workspace,{...receipt,entries:[entry],links:[]});
  signal.throwIfAborted();
  assert.ok(verdict.state==="valid","The recorded BIM browser product changed");
}

/** ♻️ Releases raw export files and keeps only the receipt after a sealed package. */
export async function finalizeBimRawScratchV1(scratch:string,identity:Readonly<{dev:bigint;ino:bigint}>,complete:boolean){
  const actual=await lstat(scratch,{bigint:true});
  assert.ok(actual.isDirectory()&&actual.dev===identity.dev&&actual.ino===identity.ino,"Raw export scratch changed before cleanup");
  await rm(complete?join(scratch,"raw"):scratch,{recursive:true,force:true});
}

async function readPinned(file:string,pin:string){
  assert.ok((await lstat(file)).isFile(),"Expected a physical BIM build receipt");
  const bytes=await readFile(file);
  assert.equal(sha(bytes),pin,"A BIM build receipt differs from its pin");
  return JSON.parse(bytes.toString("utf8"));
}

async function command(executable:string,args:string[],cwd:string,env:NodeJS.ProcessEnv,signal:AbortSignal){
  signal.throwIfAborted();
  const child=spawn(executable,args,{cwd,env,stdio:"inherit",windowsHide:true});
  const stop=()=>child.kill("SIGTERM");
  signal.addEventListener("abort",stop,{once:true});
  if(signal.aborted)stop();
  try {
    const status=await new Promise<number|null>((finish,fail)=>{
      child.once("error",fail);
      child.once("close",finish);
    });
    signal.throwIfAborted();
    assert.equal(status,0,"The BIM packaging command failed");
  } finally {signal.removeEventListener("abort",stop);}
}

async function main(){
  const [candidateFile,candidatePin,buildFile,buildPin,output,baselinePin,producerPin,...previous]=process.argv.slice(2);
  assert.ok(candidateFile&&buildFile&&output&&[candidatePin,buildPin,baselinePin,producerPin].every(value=>digest.test(value??"")),
    "Provide candidate receipt and hash, quarantined build receipt and hash, compact output, and reviewed previous releases");
  assert.equal(bimPageStartProducerPinV1(),producerPin,"Page startup producer changed before packaging");
  const candidate=await readPinned(candidateFile!,candidatePin!),build=await readGuardedBimBuildV1(buildFile!,buildPin!);
  const [{compileJsonSchemaSubset},{withVerifiedCheckoutSnapshotV1},{bootstrapRepoCommandV1},{BIM_PAGES_BUDGET_PATHS_V1,verifyBimFileInventoryV1,sealBimPagesCandidateV1,readSealedBimPagesCandidateV1},{default:rawSchema}]=await Promise.all([
    import("../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"),
    import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),
    import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🚪️command/🟦️.ts"),
    import("./pages-install.ts"),
    import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧬️raw/🔣️.json"),
  ]);
  assert.ok(candidate.schema==="semio.bim.candidate-source/v1"&&digest.test(candidate.digest??"")&&
    build.candidateReceipt===candidatePin&&build.candidateDigest===candidate.digest,
    "Quarantined build and BIM candidate source do not match");
  assert.ok(previous[0]==="--baseline"&&previous[2]===baselinePin&&previous[3]==="--checkout"&&previous[5]==="--previous",
    "Both reviewed Pages upgrade cohorts and the exact baseline pin are required");
  const {package:reportFile}=bimArtifactReceiptPathsV1(generated,candidatePin!,baselinePin!,producerPin!);
  const outputRoot=resolve(output!);
  assert.notEqual(outputRoot,reportFile,"The compact output overlaps its release receipt");
  try {await lstat(reportFile);throw Error("A BIM package receipt already exists for this source");}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  assert.equal(dirname(outputRoot),resolve(generated),"Compact output must be a fresh ticket-generated directory");
  try {await lstat(outputRoot);throw Error("Compact output already exists");}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  assert.ok(await realpath(build.workspace)===build.workspace&&build.state===join(build.workspace,".cache")&&
    await realpath(build.state)===build.state&&inside(build.state,build.raw)&&inside(build.workspace,build.storeReceipt),
    "Quarantined BIM product paths differ from the owned workspace");
  const storeReceipt=await readPinned(build.storeReceipt,build.storeReceiptSha256);

  const controller=new AbortController(),{signal}=controller,cancel=()=>controller.abort(new Error("BIM packaging cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  try {
    const packaged=await withVerifiedCheckoutSnapshotV1({workspace:candidate.origin,digest:candidate.digest,signal,immutableFiles:true},async held=>{
      assert.equal(held.root,candidate.root,"The held packaging source differs from the build candidate");
      await held.requireFiles(BIM_PAGES_BUDGET_PATHS_V1);
      console.log("Verifying the recorded BIM browser product.");
      await verifyBimRawStoreV1(build.workspace,build.raw,storeReceipt,signal);
      const scratch=await mkdtemp(join(build.state,"rx-")),bundle=join(scratch,"raw");
      const identity=await lstat(scratch,{bigint:true});
      let complete=false;
      try{
        const environment:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en",SEMIO_BUILD_MODE:"release",SEMIO_MACHINE_STATE_DIRECTORY:build.state};
        for(const key of ["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_OWNED_SOURCE_SNAPSHOT"])
          delete environment[key];
        const entry=join(build.workspace,"📜️script.ts");
        const operation=["dev","browser-pack",variant,build.raw,bundle,"--raw"];
        const [executable,args,bound]=bootstrapRepoCommandV1(build.workspace,operation,environment,
          ["repo","tools","exec","--light","bun","--",entry]);
        const capacityEnvironment=Object.fromEntries(Object.entries(bound).filter((entry):entry is [string,string]=>typeof entry[1]==="string"));
        const previousState=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
        try{
          process.env.SEMIO_MACHINE_STATE_DIRECTORY=build.state;
          await withBimCandidatePlannedRuntimeV1({workspace:build.workspace,source:held.root,digest:candidate.digest,
            argv:operation,commandId:"browser-pack",environment:bound,capacityEnvironment,signal},issued=>
            withBimPrivateBuildRuntimeV1(issued,[relative(build.workspace,build.storeReceipt).split(sep).join("/")],()=>
              command(executable,args,build.workspace,bound,signal)));
        }finally{
          if(previousState===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
          else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previousState;
        }
        await verifyBimRawStoreV1(build.workspace,build.raw,storeReceipt,signal);
        const rawReceiptPath=bundle+".json";
        assert.ok((await lstat(rawReceiptPath)).isFile()&&await realpath(rawReceiptPath)===rawReceiptPath,
          "Expected the physical BIM raw export receipt");
        const exportBytes=await readFile(rawReceiptPath);
        const raw=JSON.parse(exportBytes.toString("utf8"));
        assert.deepEqual(compileJsonSchemaSubset(rawSchema).validate(raw),[],"Invalid issued BIM raw export receipt");
        const expected=bindBimRawExportV1(raw,{workspace:build.workspace,source:build.raw,output:bundle});
        await verifyBimFileInventoryV1(bundle,expected,signal);
        const receipt = join(bundle,"🔌️plugin-modules","🏬️bim","🧾️receipt.json");
        assertGuardedBimComponentReceiptV1(await readFile(receipt,{encoding:"utf8",signal}),build.compiler);
        assert.equal(bimPageStartProducerPinV1(),producerPin,"Page startup producer changed before finisher");
        await command("repo",["tools","exec","--light","bun","--",finisher,held.root,bundle,outputRoot,...previous],process.cwd(),process.env,signal);
        assert.equal(bimPageStartProducerPinV1(),producerPin,"Page startup producer changed during finisher");
        await verifyBimFileInventoryV1(bundle,expected,signal);
        const sealed = await sealBimPagesCandidateV1(outputRoot, build.compiler.componentSha256, signal, build.compiler, held.root);
        const {view}=await readSealedBimPagesCandidateV1(outputRoot,sealed.receiptSha256,signal);
        await assertBimPageStartHtmlV1(await view.readFile("index.html"),producerPin!);
        complete=true;
        return {pageStartSha256:producerPin,candidateReceipt:candidatePin,buildReceipt:buildPin,baselinePin,sourceCut:build.candidateDigest,rawReceiptPath,rawReceiptSha256:sha(exportBytes),compact:outputRoot,candidateSha256:sealed.receiptSha256,componentSha256:sealed.componentSha256};
      }finally{
        await finalizeBimRawScratchV1(scratch,identity,complete);
      }
    });
    assert.equal(bimPageStartProducerPinV1(),producerPin,"Page startup producer changed before receipt publication");
    const reportPin=await publishBimCandidateReceiptV1(reportFile,packaged,signal);
    console.log(JSON.stringify({reportFile,reportPin,...packaged}));
  } finally {
    process.off("SIGINT",cancel);
    process.off("SIGTERM",cancel);
  }
}

if(import.meta.main)await main();
