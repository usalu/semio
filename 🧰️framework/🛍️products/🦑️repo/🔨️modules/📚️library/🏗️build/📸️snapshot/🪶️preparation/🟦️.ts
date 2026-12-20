import policy from "./🔣️.json" with {type:"json"};
import buildPolicy from "../../🔣️policy.json" with {type:"json"};

/** 🧮️ The script reservation needed to materialize and bind a light command's root snapshot. */
export const snapshotPreparationMegabytesV1=buildPolicy.hostCapacity.kinds.script.megabytes;

/** 🧭️ Whether the remote command uses the public light root capture route. */
export const snapshotPreparationRemoteOperationV1=(operation:string):boolean=>policy.operations.includes(operation);

/** 🎫️ Passes a task's existing reservation only to the snapshot preparation phase. */
export function snapshotPreparationCarryV1(grant:Readonly<Record<string,string>>):Readonly<Record<string,string>>{
 const {SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:plan}=grant;
 return id&&plan?{[policy.environment.grant]:id,[policy.environment.plan]:plan}:{};
}

/** 📥️ Binds a carried task reservation for preparation, alongside the original execution environment. */
export function snapshotPreparationGrantOfV1(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv|undefined{
 const {[policy.environment.grant]:id,[policy.environment.plan]:plan}=environment;
 return id!==undefined||plan!==undefined?{...environment,SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:plan}:undefined;
}

/** ✂️ Removes the preparation-only capability before starting the execution child. */
export function snapshotPreparationChildEnvironmentV1(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{
 const {[policy.environment.grant]:_grant,[policy.environment.plan]:_plan,...child}=environment;
 return child;
}
