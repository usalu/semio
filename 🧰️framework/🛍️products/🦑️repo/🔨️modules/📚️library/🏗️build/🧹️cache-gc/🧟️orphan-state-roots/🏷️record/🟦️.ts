import {realpathSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {MACHINE_STATE_PROTECTION_V1 as PROTECTION} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../../../🚉️land/🏷️checkout/🟦️.ts";

/** 🏷️ Leaves beside a state directory of the machine the record of the checkout that uses it: its name is only a hash, so without this record nobody can prove later that the checkout is gone. A state directory the machine declared elsewhere gets none.
 * @see ../🟦️.ts `machineStateRootProofV1` */
export function recordMachineStateCheckoutV1(directory:string,root:string,home:string=homedir()):void{
 if(dirname(directory)!==join(home,PROTECTION.stateFolder))return;
 writeLandCheckoutRecordV1(directory,realpathSync(root));
}
