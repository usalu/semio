import {existsSync,lstatSync,realpathSync} from "node:fs";
import {join,posix,resolve,dirname,relative} from "node:path";
import {cargoLockOwnerManifestsV1} from "../../../🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts";
import {discoverCargoWorkspaces} from "../🟦️.ts";

/** 🔄️ The manifests `repo run workspace:deps-cargo` and `deps-cargo-lock` synchronize: every admitted repository workspace and every other workspace that owns a `Cargo.lock` (bridges and lone packages included), the latter derived from the same inventory `repo stage lock` and the land lock check read, so the sync can never skip a workspace those gates require.
 * @see ../../../🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts cargoLockOwnerManifestsV1 */
export function cargoSyncManifestsV1(root:string):readonly string[]{
 const admitted=discoverCargoWorkspaces(root).map(owner=>owner.manifest);
 return [...new Set([...admitted,...cargoLockOwnerManifestsV1(root).filter(manifest=>existsSync(join(root,posix.dirname(manifest),"Cargo.lock")))])].sort();
}

/** 🎯️ Requires one canonical declared workspace owner and its existing physical lock. */
export function selectedCargoSyncManifestV1(root:string,manifest:string,roster:readonly string[]=cargoSyncManifestsV1(root)):string{
 if(!manifest||manifest.length>256||manifest.includes("\\")||manifest.includes("\0")||posix.isAbsolute(manifest)||posix.normalize(manifest)!==manifest||manifest.split("/").some(part=>part===".."||part===".")||!roster.includes(manifest))throw Error("Declared repository Cargo workspace manifest required");
 const base=realpathSync(root),file=resolve(root,manifest),lock=join(dirname(file),"Cargo.lock");
 for(const path of [file,lock])if(!lstatSync(path).isFile()||realpathSync(path)!==join(base,relative(root,path)))throw Error("Physical Cargo owner and existing lock required");
 return manifest;
}
