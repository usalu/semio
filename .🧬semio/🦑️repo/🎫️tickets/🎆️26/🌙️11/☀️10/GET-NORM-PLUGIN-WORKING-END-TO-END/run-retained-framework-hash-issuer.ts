#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {join} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {withAdmittedCompilerStoreV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {withCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {scopedSnapshotLockRootsV1,settleSnapshotCargoLocksV1,stagedCargoLockEnsurerV1,type CheckoutSettlerV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {cargoWorkspaceForManifest,discoverCargoWorkspaces,publishSelectedCargoWorkspaceMembershipV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withCompilerWorkspaceSharedWriteV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {runRetainedExactIssuerLawV1} from "./retained-exact-issuer-law.ts";

const manifest="🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust/Cargo.toml",lock="🧰️framework/Cargo.lock",entries=["🧰️framework",".cargo","Cargo.toml","Cargo.lock","rust-toolchain.toml","rustfmt.toml","package.json","bun.lock","bunfig.toml","tsconfig.json","📋️project.json","🔒️dependencies.json","📋️build-owners.json","📜️script.ts"];
const pins=(root:string)=>{const parsed=Bun.TOML.parse(readFileSync(join(root,lock),"utf8")) as {package?:Array<{name:string;version:string;source?:string;checksum?:string}>};if(!Array.isArray(parsed.package))throw Error("Actual Framework lock packages required");return JSON.stringify(parsed.package.filter(row=>row.source!==undefined).map(row=>[row.name,row.version,row.source,row.checksum??null]).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b))));};
const membership=(root:string)=>{const owner=cargoWorkspaceForManifest(root,manifest);if(owner.manifest!=="🧰️framework/Cargo.toml")throw Error("Exact Framework workspace required");publishSelectedCargoWorkspaceMembershipV1(root,owner,"check",discoverCargoWorkspaces(root));};

/** 📸️ Settles only the Framework lock inside one held focused checkout and runs its real issuer law. */
class RetainedFrameworkHashIssuer extends BundleScript{
 async run(segments:string[]):Promise<void>{
  assert.equal(segments.length,0);const workspace=this.repoRoot,invocation=this.invocation,control=scriptCompilerAdmissionControlV1(invocation,"framework:held-hash-issuer",0);membership(workspace);
  const settle:CheckoutSettlerV1=input=>withAdmittedCompilerStoreV1(workspace,"prototype",control,process.env,async(store,actual)=>{input.signal.throwIfAborted();membership(input.stage);const before=pins(input.stage),home=store.environment.CARGO_HOME;if(!home)throw Error("Actual bounded Cargo registry home required");requireNativeStoragePathV1(store.storage.backing.root,home);const leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory,scope={manifests:[manifest],workspaceManifest:(stage:string,path:string)=>cargoWorkspaceForManifest(stage,path).manifest},roots=await scopedSnapshotLockRootsV1({...input,manifests:scope.manifests,workspaceManifest:scope.workspaceManifest});assert.deepEqual(roots,["🧰️framework"]);
   const registry=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"cargo:registry:"+home,mode:"shared",sharedCohort:true,owner:randomBytes(8).toString("base64url"),signal:actual.signal,control:actual});try{return await withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,actual,async writer=>{const ensure=stagedCargoLockEnsurerV1(async(args,cwd,signal)=>{signal.throwIfAborted();const result=await captureOwnedCommandResultV1("cargo",args,cwd,{control:writer,env:{...store.environment,CARGO_NET_OFFLINE:"true"},output:{maximumBytes:16777216,maximumLines:65536}});signal.throwIfAborted();return result;});const changed=await settleSnapshotCargoLocksV1({...input,scope,ensure,strict:true,memo:false});membership(input.stage);if(pins(input.stage)!==before)throw Error("Framework registry pins changed during offline lock settlement");return changed;},"offline-workspace-lock");}finally{registry.release();}});
  await withCheckoutSnapshotV1({workspace,entries,closure:entries,omitGeneratedOutputs:true,churn:"tolerant",settle,signal:control.signal,onProgress:event=>process.stderr.write(event.text+"\n")},async snapshot=>{console.log(JSON.stringify({sourceRoot:snapshot.root,sourceDigest:snapshot.digest,files:snapshot.files,bytes:snapshot.bytes}));await runRetainedExactIssuerLawV1(workspace,invocation,snapshot.digest);});
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",RetainedFrameworkHashIssuer),{invocation}));
