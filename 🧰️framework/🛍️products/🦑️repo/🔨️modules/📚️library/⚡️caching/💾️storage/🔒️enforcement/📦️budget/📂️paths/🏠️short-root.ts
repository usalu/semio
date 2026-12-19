import {homedir} from "node:os";
import {isAbsolute,join,normalize,resolve} from "node:path";
import {checkoutShortParentV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 🏠️ The machine-local short root of a checkout (`~/.l/<4 hex>`, the placement of the cut store, the snapshot lanes and the scratch overlays), derived from the live checkout the command belongs to: inside a snapshot lane the live root it was cut from (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`), so a lane never births an image of its own.
 * @see ../🔣️policy.json `placement`
 * @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts */
export function repositoryShortRootV1(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env,home:string=homedir(),deviceOf?:(path:string)=>number|undefined):string{
 const live=environment[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
 return checkoutShortParentV1(live!==undefined&&isAbsolute(live)&&normalize(live)===live?live:resolve(workspace),environment,home,deviceOf);
}

/** 🧭️ The absolute directory one authored partition row names: below the short root of the checkout for `placement` `short-root`, below the checkout itself otherwise. Pure placement, no machine-state redirection.
 * @see ../🧬️schema/🔣️.json */
export function repositoryPartitionRowDirectoryV1(workspace:string,row:Readonly<{directory:string;placement?:string}>,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 return join(row.placement==="short-root"?repositoryShortRootV1(workspace,environment):resolve(workspace),...row.directory.split("/"));
}
