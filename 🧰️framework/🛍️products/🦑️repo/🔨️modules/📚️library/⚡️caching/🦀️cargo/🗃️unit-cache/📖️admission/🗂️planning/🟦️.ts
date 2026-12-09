import {profilePhaseV1} from "../../../../../🏗️build/⏱️profile/🟨️.mjs";
import {unitCacheRootV1} from "../../🚪️launch/🟦️.ts";
import {unitAdmissionMemoV1} from "../🟦️.ts";
import {foreignDigestMemoV1} from "../📚️foreign/🟦️.ts";
import {join} from "node:path";
import {actualCargoCompilerPlanningPortV1,cargoPlanMemoV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";

/** 🗂️ The planning port of a repository compile: foreign (registry) crate sources are inventoried through the digest book kept under the store's unit cache, so an unchanged crate directory is stamped, not re-hashed. Shared by `bun repo cargo` and repository tests. */
export function repositoryCargoPlanningPortV1(store:Readonly<{root:string}>){const port=actualCargoCompilerPlanningPortV1({digests:foreignDigestMemoV1(unitCacheRootV1(store.root)),plans:cargoPlanMemoV1(join(unitCacheRootV1(store.root),UNIT_CACHE_POLICY_V1.layout.plans))}),plans=port.plans!;return{...port,plans:{recall:(...row:Parameters<typeof plans.recall>)=>profilePhaseV1("cargo.plan.recall",()=>plans.recall(...row)),remember:(...row:Parameters<typeof plans.remember>)=>profilePhaseV1("cargo.plan.remember",()=>plans.remember(...row))},cfg:(...row:Parameters<typeof port.cfg>)=>profilePhaseV1("cargo.plan.cfg",()=>port.cfg(...row)),sourceInputs:(...row:Parameters<typeof port.sourceInputs>)=>profilePhaseV1("cargo.plan.foreign-inventory",()=>port.sourceInputs(...row)),compiler:(...row:Parameters<typeof port.compiler>)=>profilePhaseV1("cargo.plan.compiler",()=>port.compiler(...row)),capture:(...row:Parameters<typeof port.capture>)=>profilePhaseV1("cargo.plan.capture",()=>port.capture(...row),row[1].slice(0,3).join(" "))};}
/** 📖️ The source admission memo of a repository compile, keyed by the store's toolchain digest and kept under its unit cache, so the second admission of an unchanged unit reads no source byte. Shared by `bun repo cargo` and repository tests. */
export function repositoryCargoSourceMemoV1(store:Readonly<{root:string;toolchain:Readonly<{digest:string}>}>){return unitAdmissionMemoV1(unitCacheRootV1(store.root),store.toolchain.digest);}
