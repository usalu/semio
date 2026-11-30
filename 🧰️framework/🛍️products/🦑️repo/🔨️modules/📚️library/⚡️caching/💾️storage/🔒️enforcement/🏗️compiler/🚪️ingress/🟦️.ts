import {admitRepositoryCompilerEnvironmentV1} from "./🌍️environment/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import policy from "./🔣️policy.json" with {type:"json"};
/** 🧵️ The rustc wrapper of a launched Cargo: the one the caller chose (an empty one is a deliberate plain run, the unit cache lanes use it), else the authored wrapper of the policy (the `rustc-wrapper` of `.cargo/config.toml`). A caller that merely unsets `RUSTC_WRAPPER` therefore still gets the admission scheduler, which bounds the authored `-Z threads=0` to the admitted count and gives an ungranted compiler one thread, with no change of the authored rustflags (no fingerprint change, no rebuild).
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧵️plain-cargo/🟦️.ts */
export function repositoryCompilerWrapperV1(environment:Readonly<Record<string,string|undefined>>):string{return environment.RUSTC_WRAPPER??policy.wrapper;}

/** 🔐️ Enables the selected compiler only after rechecking an actually issued live enforcing reservation. */
export async function repositoryCompilerLaunchEnvironmentV1(storage:NativeStorageReservationV1,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>):Promise<Readonly<Record<string,string|undefined>>>{requireNativeStorageReservationV1(storage,control);if(validateJsonSchemaSubset(schema,policy).length||storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler ingress policy and storage required");await storage.recheck();admitRepositoryCompilerEnvironmentV1(environment);return Object.freeze({...environment,RUSTC:environment.RUSTC??policy.compiler,RUSTC_WRAPPER:environment.RUSTC_WRAPPER??""});}
