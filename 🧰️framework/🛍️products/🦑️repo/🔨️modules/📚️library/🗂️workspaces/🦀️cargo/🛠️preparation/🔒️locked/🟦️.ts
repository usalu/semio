import {resolve} from "node:path";
import {cargoPreparationInputV1} from "../🧾️custody/🟦️.ts";
import {assertCargoPreparationCutInputsV1} from "../🧾️custody/📸️cut/🟦️.ts";
import {assertCargoPreparedLockV1} from "../🔁️replan/🟦️.ts";
import type {CargoDependencyPairRunnerV1} from "../🟦️.ts";
import { refuseWorkspacesV1 } from "../../../📖️texts/🟦️.ts";

/** 🔒️ Fetches the dependencies of a prepared overlay under the exact lock of the held cut. */
export async function fetchRetainedCargoLockV1(root:string,sourceRoot:string,manifest:string,lock:string,signal:AbortSignal,run:CargoDependencyPairRunnerV1):Promise<void>{
 signal.throwIfAborted();
 const observed=cargoPreparationInputV1(root,resolve(root,lock),"file");
 if(!observed.sha256)throw refuseWorkspacesV1("invalid","cargo.captured-cargo-lock-required");
 assertCargoPreparationCutInputsV1(root,sourceRoot,[observed]);
 await run(["fetch","--locked","--manifest-path",manifest],root,signal);
 signal.throwIfAborted();
 assertCargoPreparedLockV1(observed.path,observed.sha256,cargoPreparationInputV1(root,observed.path,"file").sha256);
 assertCargoPreparationCutInputsV1(root,sourceRoot,[observed]);
}
