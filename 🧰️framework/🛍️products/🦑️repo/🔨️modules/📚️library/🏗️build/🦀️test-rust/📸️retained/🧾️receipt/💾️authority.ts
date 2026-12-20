import {createHash} from "node:crypto";
import {requireLiveCompilerCapacityScopeV1,type CompilerCapacityFactsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🪆️scope/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {recheckRepositoryCompilerStoreLaneV1,requireRepositoryCompilerStoreV1,type RepositoryCompilerStoreV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {repositoryRustScopedCompilerIdentityV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts";
import {rustupHostTripleV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🖥️host/🟦️.ts";
import type {RetainedRustExecutionAuthorityV1} from "./🟦️.ts";

/** 🧾️ Reads receipt data from the currently issued compiler lane, capacity scope and pinned native toolchain. */
export async function readRetainedRustExecutionAuthorityV1(input:Readonly<{
 workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl;base:RepositoryCompilerStoreV1;lane:RepositoryCompilerStoreV1;facts:CompilerCapacityFactsV1;
}>):Promise<RetainedRustExecutionAuthorityV1>{
 const {workspace,invocation,control,base,lane,facts}=input;
 const capacity=requireLiveCompilerCapacityScopeV1(facts,control);
 requireRepositoryCompilerStoreV1(base,workspace,invocation,control);
 const {platform,arch}=process;
 if((platform!=="darwin"&&platform!=="linux"&&platform!=="win32")||(arch!=="arm64"&&arch!=="x64"))throw Error("Supported native Rust worker required");
 const triple=rustupHostTripleV1(platform,arch);
 await recheckRepositoryCompilerStoreLaneV1(base,lane,invocation,control);
 if(lane.toolchain!==base.toolchain||lane.toolchain.host!==triple||lane.storage.allocation.kind!=="compiler-workspace"||lane.storage.allocation.phase!=="committed")throw Error("Original native compiler workspace and host toolchain required");
 await lane.toolchain.recheck();
 const compiler=repositoryRustScopedCompilerIdentityV1(lane.toolchain,control,triple),allocation=lane.storage.allocation.id,identity=lane.storage.backing.identity;
 const store=Object.freeze({allocation,backing:createHash("sha256").update(identity).digest("hex")});
 await recheckRepositoryCompilerStoreLaneV1(base,lane,invocation,control);
 requireLiveCompilerCapacityScopeV1(facts,control);
 return Object.freeze({platform,arch,triple,compiler,store,capacity});
}
