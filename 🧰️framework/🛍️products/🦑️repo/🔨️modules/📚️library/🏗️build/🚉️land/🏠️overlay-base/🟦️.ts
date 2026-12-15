import {homedir} from "node:os";
import {resolve} from "node:path";
import {checkoutShortParentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";

/** 🗂️ The short parent of the scratch overlays of one checkout, the ONE placement shared with the cut store (`<base>/c`) and the snapshot lanes (`<base>/s`): every clone source and its overlay sit on one volume. It is derived by `checkoutShortParentV1` (the repo-owned overlay volume `~/.lv/o/<4 hex>` where the platform has one, else `~/.l/<4 hex>` on the device of the checkout, always shorter than a checkout below `~/Documents`): the repository limits every path to 256 characters and a Unix socket path must stay below `SUN_LEN` (104 on macOS), so an overlay may not sit deep in a platform cache directory.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts */
export const landOverlayBaseV1=(root:string,environment:NodeJS.ProcessEnv=process.env,home:string=homedir(),deviceOf?:(path:string)=>number|undefined,volumeOf?:(home:string)=>string|undefined):string=>checkoutShortParentV1(resolve(root),environment,home,deviceOf,undefined,volumeOf);
