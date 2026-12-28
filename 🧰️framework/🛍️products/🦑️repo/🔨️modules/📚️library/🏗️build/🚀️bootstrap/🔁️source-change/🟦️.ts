import {withContainedIssuedResourceControlV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🔁️ Refuses a bootstrap whose defining manifest or lock changed during its walk. */
export class BuildBootstrapSourceChangedErrorV1 extends Error{constructor(){super("Build bootstrap defining Source changed");this.name="BuildBootstrapSourceChangedErrorV1";}}

/** 🧱️ Drains each bootstrap attempt before retrying only its typed source change. */
export async function withBuildBootstrapSourceRetriesV1<T>(control:ResourceLeaseControl,restarts:number,attempt:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 for(let left=restarts;;left--){
  checkResourceLeaseControl(control);
  const result=await withContainedIssuedResourceControlV1(control,attempt);
  if(result.status==="completed")return result.value;
  if(!(result.error instanceof BuildBootstrapSourceChangedErrorV1)||left<1)throw result.error;
 }
}
