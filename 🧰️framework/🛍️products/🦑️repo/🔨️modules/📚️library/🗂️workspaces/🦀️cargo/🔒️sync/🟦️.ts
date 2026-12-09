import {existsSync} from "node:fs";
import {join,posix} from "node:path";
import {cargoLockOwnerManifestsV1} from "../../../🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts";
import {discoverCargoWorkspaces} from "../🟦️.ts";

/** 🔄️ The manifests `repo run workspace:deps-cargo` and `deps-cargo-lock` synchronize: every admitted repository workspace and every other workspace that owns a `Cargo.lock` (bridges and lone packages included), the latter derived from the same inventory `repo stage lock` and the land lock check read, so the sync can never skip a workspace those gates require.
 * @see ../../../🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts cargoLockOwnerManifestsV1 */
export function cargoSyncManifestsV1(root:string):readonly string[]{
 const admitted=discoverCargoWorkspaces(root).map(owner=>owner.manifest);
 return [...new Set([...admitted,...cargoLockOwnerManifestsV1(root).filter(manifest=>existsSync(join(root,posix.dirname(manifest),"Cargo.lock")))])].sort();
}
