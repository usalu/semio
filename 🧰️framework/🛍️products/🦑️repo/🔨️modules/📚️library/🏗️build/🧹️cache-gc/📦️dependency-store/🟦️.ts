import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 📦️ The dependency store the cache collector works on: the mount `m` of the dependency partition where this machine keeps it, so a declared machine state directory is collected instead of the untouched one of the checkout.
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts */
export function dependencyStoreDirectoryV1(root:string,partitionDirectory:string):string{
 return machinePathV1(root,...partitionDirectory.split("/"),"m");
}
