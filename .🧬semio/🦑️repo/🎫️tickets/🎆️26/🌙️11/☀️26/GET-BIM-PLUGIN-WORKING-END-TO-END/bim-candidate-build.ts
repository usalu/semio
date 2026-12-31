import assert from "node:assert/strict";
import { lstatSync,readFileSync } from "node:fs";
import { isAbsolute,join,relative,sep } from "node:path";
import { fileURLToPath } from "node:url";
import { link,lstat,mkdtemp,rm,writeFile } from "node:fs/promises";
import { bimArtifactReceiptPathsV1 } from "./bim-candidate-artifacts.ts";
import { withBimBuildDependencyProjectionV1 } from "./bim-build-dependency-scope.ts";
import { withBimCandidatePlannedRuntimeV1 } from "./bim-candidate-planned-runtime.ts";
import { bimReleaseFollowupCountV1,bimReleaseToolingReviewPinV1 } from "./bim-candidate-source-run.ts";
import proofSchema from "./bim-quarantined-build.schema.json";

const digest=/^[a-f0-9]{64}$/u, sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const task="@semio-tech/framework-os-dev:build-bim-react-release";
const [proofFile,proofPin,extra]=process.argv.slice(2);
assert.ok(!extra&&proofFile&&digest.test(proofPin??""),"Provide the assembled BIM source receipt and its exact hash");
const proofBytes=readFileSync(proofFile!);
assert.equal(sha(proofBytes),proofPin,"The assembled BIM source receipt changed");
const source=JSON.parse(proofBytes.toString("utf8"));
assert.ok(source.schema==="semio.bim.candidate-source/v1"&&digest.test(source.digest??"")&&
  isAbsolute(source.origin??"")&&isAbsolute(source.root??"")&&Array.isArray(source.followups)&&source.followups.length>0&&source.followups.every((pin:unknown)=>typeof pin==="string"&&digest.test(pin)),
  "The assembled BIM source receipt lacks the complete release selection");
assert.ok(source.sourceLayer?.reviewReceipt===bimReleaseToolingReviewPinV1&&
  source.followups.length===bimReleaseFollowupCountV1&&source.followups.at(-1)===source.sourceLayer.receipt,
  "The BIM release requires the final reviewed tooling layer");
const {build:reportFile}=bimArtifactReceiptPathsV1(generated,proofPin!);
try {await lstat(reportFile);throw Error("A native BIM build receipt already exists for this source");}
catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}

const [{bimBuildSourceVerifierV1,withBimPrivateWorkspaceV1},{snapshotDoorV1},{snapshotRunV1},{snapshotSourcePlanV1},
  {bootstrapRepoCommandV1},{repositoryCachePartitionRootV1},{viteStorageLayoutV1},{parseStoreReceiptV1},{compileJsonSchemaSubset},
  {readBimReleaseEvidenceV1},{withVerifiedCheckoutSnapshotV1}]=await Promise.all([
  import("./bim-private-workspace.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🚪️command/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs"),
  import("../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"),
  import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧾️bim-evidence/🟦️.ts"),
  import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),
]);
const validate=compileJsonSchemaSubset(proofSchema),controller=new AbortController();
const cancel=()=>controller.abort(new Error("Private BIM release build cancelled"));
process.once("SIGINT",cancel);
process.once("SIGTERM",cancel);
try {
  let published:Readonly<{path:string;dev:bigint;ino:bigint}>|undefined;
  const completed=await withBimPrivateWorkspaceV1({...source,signal:controller.signal},async owned=>{
    const {workspace,state}=owned;
    const prefix=process.cwd(), previousState=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_MACHINE_STATE_DIRECTORY:state,SEMIO_SOURCE_SNAPSHOT_FRESH:"1",SEMIO_BIM_RELEASE_EVIDENCE:"1"};
    for (const key of ["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_OWNED_SOURCE_SNAPSHOT"])
      delete (environment as NodeJS.ProcessEnv)[key];
    const args=["run",task,"--language=en","--configuration=release","--skip-cache","--skip-remote-cache"], typed=["repo",...args];
    const [, ,bound]=bootstrapRepoCommandV1(workspace,args,environment);
    const plan=snapshotSourcePlanV1({root:workspace,operation:args,choice:"snapshot",environment:bound});
    assert.ok(plan?.kind==="snapshot"&&plan.task===task&&plan.outputs.length,"BIM release task has no declared snapshot publication");
    const declared=plan.outputs.find(path=>path.endsWith("/build-bim-react-release.json"));
    assert.ok(declared,"BIM release target no longer declares its store receipt");
    const entry=join(workspace,"📜️script.ts");
    assert.ok(lstatSync(entry).isFile(),"The authenticated candidate has no repository entry");
    type Receipt=Extract<Awaited<ReturnType<typeof snapshotRunV1>>,{kind:"spawned"}>["receipt"];
    let receipt:Receipt|undefined;
    console.log(JSON.stringify({status:"private-workspace-ready",workspace,state,digest:owned.source.digest}));
    try {
      process.chdir(workspace);
      process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
      const capacityEnvironment=Object.fromEntries(Object.entries(bound).filter((entry):entry is [string,string]=>typeof entry[1]==="string"));
      const code=await withBimCandidatePlannedRuntimeV1({
        workspace,source:owned.source.root,digest:owned.source.digest,argv:args,commandId:"run",
        environment:bound,capacityEnvironment,signal:controller.signal,
      }, issued=>withBimBuildDependencyProjectionV1(owned,issued,async projection=>{
        const verifySource=await bimBuildSourceVerifierV1(owned,plan.outputs,(lane,signal)=>projection.bindings(lane.snapshotRoot,signal));
        return snapshotDoorV1(workspace,typed,args,bound,undefined,{
          source:"snapshot",
          capture:async (request,ports,limits)=>{
            const result=await snapshotRunV1({...request,entry,cwd:workspace},{...ports,link:projection.link,verifySource},limits);
            if(result.kind==="spawned")receipt=result.receipt;
            return result;
          },
        });
      }));
      controller.signal.throwIfAborted();
      assert.equal(code,0,"The native BIM release build did not complete successfully");
      assert.ok(receipt?.consistent&&receipt.liveRoot===workspace&&receipt.mode==="root"&&isAbsolute(receipt.snapshotRoot)&&receipt.snapshotRoot!==workspace,"The native build did not return its verified source lane");
      const storeReceipt=join(workspace,declared),storeBytes=readFileSync(storeReceipt);
      const store=parseStoreReceiptV1(storeBytes.toString("utf8"));
      assert.equal(store.project,"@semio-tech/framework-os-dev","BIM store receipt belongs to a different project");
      assert.equal(store.target,"build-bim-react-release","BIM store receipt belongs to a different target");
      assert.ok(store.entries.length||store.links.length,"BIM release receipt has no recorded content");
      const raw=viteStorageLayoutV1(repositoryCachePartitionRootV1(workspace,"products"),"release","os-dev:bim:react").output;
      const inside=relative(state,raw);
      assert.ok(inside&&!isAbsolute(inside)&&inside!==".."&&!inside.startsWith(".."+sep),
        "The raw product is not within the private build's machine state");
      assert.ok(lstatSync(join(raw,"index.html")).isFile(),"The BIM compiler did not expose a raw HTML product");
      const evidence=await readBimReleaseEvidenceV1(workspace,controller.signal);
      assert.ok([receipt.snapshotRoot,workspace].includes(evidence.sourceOrigin),"BIM compiler evidence came from a different build lane");
      await withVerifiedCheckoutSnapshotV1({workspace:evidence.sourceOrigin,digest:evidence.sourceDigest,signal:controller.signal,immutableFiles:true},async held=>{
        assert.equal(held.root,evidence.sourceRoot,"BIM compiler evidence names a different managed source");
        await held.requireFiles([relative(held.root,evidence.manifest).split(sep).join("/")]);
      });
      const {sourceRoot,provenance,provenanceSha256,componentSha256,componentReceiptSha256}=evidence;
      const compiler={sourceRoot,provenance,provenanceSha256,componentSha256,componentReceiptSha256};
      const report={schema:"semio.bim.quarantined-build/v1",task,candidateReceipt:proofPin,candidateDigest:source.digest,
        laneDigest:receipt.digest,laneRoot:receipt.snapshotRoot,workspace,state,raw,storeReceipt,storeReceiptSha256:sha(storeBytes),compiler};
      assert.deepEqual(validate.validate(report),[],"The quarantined BIM build proof is invalid");
      return {reportFile,report};
    } finally {
      process.chdir(prefix);
      if(previousState===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
      else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previousState;
    }
  },{
    commit:async value=>{
      const directory=await mkdtemp(join(generated,"bp-"));
      try{
        const pending=join(directory,"proof.json");
        await writeFile(pending,JSON.stringify(value.report,null,2)+"\n",{flag:"wx",signal:controller.signal});
        const identity=await lstat(pending,{bigint:true});
        controller.signal.throwIfAborted();
        await link(pending,value.reportFile);
        published={path:value.reportFile,dev:identity.dev,ino:identity.ino};
      }finally{await rm(directory,{recursive:true,force:true});}
    },
    rollback:async()=>{if(published){const actual=await lstat(published.path,{bigint:true});assert.ok(actual.isFile()&&actual.dev===published.dev&&actual.ino===published.ino,"Published proof changed before rollback");await rm(published.path);}},
  });
  console.log(JSON.stringify({reportFile:completed.reportFile,...completed.report}));
} finally {
  process.off("SIGINT",cancel);
  process.off("SIGTERM",cancel);
}
