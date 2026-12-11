import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

/** 🏷️ The only argument of a process that serves as a closure walk child from the snapshot its parent runs from, instead of running a command.
 * @see ../🟨️.mjs `createWalkFarmV1` */
export const WALK_FARM_CHILD_ROLE_V1="--semio-role=walk-farm-child";
/** 🧭️ The variable that hands the workspace root and the registered deriver name (`null`: the inference deriver) to a captured walk child as one JSON text, because it cannot take them as arguments. */
export const WALK_FARM_CHILD_VARIABLE_V1="SEMIO_WALK_FARM_CHILD";
/** 📚️ The derivers a captured walk child may serve, by registered name: a child started from a snapshot imports only these, never a path a peer edits meanwhile. */
export const WALK_FARM_CHILD_MODULES_V1=Object.freeze({"owner-deriver":()=>import("../../../../📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs")});

/** 🪆️ How walk children start from the snapshot their parent runs from: the captured loader with the snapshot digest and the walk child role, a private snapshot file the loader reads, the root and the deriver name as variables; `cleanup` removes the snapshot file once the farm and its children are gone.
 * @see ../../../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs `capturedSliceLaunchV1`, the same rule for slice workers */
export function capturedWalkFarmLaunchV1(launch,{root,moduleName}){
 if(moduleName!==undefined&&!Object.hasOwn(WALK_FARM_CHILD_MODULES_V1,moduleName))throw new Error("Registered walk farm child module required");
 const directory=mkdtempSync(join(tmpdir(),"semio-walk-image-")),file=join(directory,"snapshot.json");
 try{writeFileSync(file,launch.text(),{flag:"wx",mode:0o600});}catch(error){rmSync(directory,{recursive:true,force:true});throw error;}
 let removed=false;
 return Object.freeze({
  command:launch.command,
  arguments:Object.freeze([...launch.arguments,WALK_FARM_CHILD_ROLE_V1]),
  environment:Object.freeze({...launch.environment,SEMIO_GRAPH_WORKER_SNAPSHOT:file,[WALK_FARM_CHILD_VARIABLE_V1]:JSON.stringify({root,module:moduleName??null})}),
  cleanup(){if(removed)return;removed=true;try{rmSync(directory,{recursive:true,force:true});}catch{}}
 });
}

/** 👷️ Serves as a walk child inside a process started from a captured snapshot: the root and the registered deriver name come from the variable, so every import and read answers from the generation of the parent; a deriver name the registry does not know is refused in both languages.
 * @see ../👷️child/🟨️.mjs */
export async function runCapturedWalkFarmChildV1(environment=process.env){
 const text=environment[WALK_FARM_CHILD_VARIABLE_V1];
 if(!text)throw new Error(`${WALK_FARM_CHILD_VARIABLE_V1} is required for a captured walk child / ${WALK_FARM_CHILD_VARIABLE_V1} ist für ein erfasstes Walk-Kind nötig`);
 const {root,module}=JSON.parse(text);
 if(!root)throw new Error(`${WALK_FARM_CHILD_VARIABLE_V1} names no root / ${WALK_FARM_CHILD_VARIABLE_V1} nennt keine Wurzel`);
 if(module!==null&&!Object.hasOwn(WALK_FARM_CHILD_MODULES_V1,module))throw new Error(`No registered walk deriver ${module} exists / Es gibt keinen registrierten Walk-Ableiter ${module}`);
 await import("../👷️child/🟨️.mjs");
}
