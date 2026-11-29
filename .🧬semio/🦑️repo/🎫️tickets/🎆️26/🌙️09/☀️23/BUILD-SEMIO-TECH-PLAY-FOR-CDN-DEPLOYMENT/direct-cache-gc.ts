import { receiveScriptProcessInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { runCacheLedgerV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts";

const root=process.env.SEMIO_WORKSPACE_ROOT;
if(!root)throw Error("SEMIO_WORKSPACE_ROOT required");
const only=process.env.SEMIO_DIRECT_CACHE_GC_AREA;
const dry=process.env.SEMIO_DIRECT_CACHE_GC_DRY_RUN!=="off";
await receiveScriptProcessInvocation(process.env,invocation=>runCacheLedgerV1(root,["gc",...dry?["--dry-run"]:[],"--json","--reclaim=3GiB",...only?[`--area=${only}`]:[]],invocation,scriptCompilerAdmissionControlV1(invocation,"direct-cache-gc",0)));
