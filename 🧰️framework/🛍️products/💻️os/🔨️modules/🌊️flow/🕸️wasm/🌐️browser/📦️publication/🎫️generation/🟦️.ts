import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import project from "../../../../🎁️browser-package/📦️packages/🦀️rust/📋️project.json" with {type:"json"};
import flow from "../🧬️schema/🔣️.json" with {type:"json"};
import intentSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {flowBrowserPackageRequestV1} from "../📋️contract/🟦️.ts";
/** 📋️ Projects one authored Flow graph task to output DATA; the caller must establish graph custody. */
export function flowBrowserGenerationBindingV1(value:unknown,productsRoot:string,intent:unknown):Readonly<{producer:string;graph:string;outputs:readonly Readonly<{path:string;owner:string}>[]}>{
 if(validateJsonSchemaSubset(intentSchema,intent).length||!value||typeof value!=="object")throw Error("Exact Flow release producer required");
 const task=value as {id?:unknown;project?:unknown;root?:unknown;target?:unknown;configuration?:unknown;definition?:{outputs?:unknown;metadata?:{semio?:{wasmPackageSourceV1?:{version?:unknown;sourceOwner?:unknown}}}}},meta=task.definition?.metadata?.semio?.wasmPackageSourceV1;
 if(task.project!==project.name||task.root!==project.root||task.target!=="wasm"||task.configuration!=="release"||task.id!==project.name+":wasm:release"||meta?.version!==1||meta.sourceOwner!==flow.definitions.Protocol.const.sourceOwner||JSON.stringify(task.definition?.outputs)!==JSON.stringify(project.targets.wasm.outputs))throw Error("Authored Flow release producer changed");
 const {graph}=intent as {graph:string},producer=project.name+":wasm:release",output=flowBrowserPackageRequestV1(productsRoot,{version:1,mode:"release"});
 return Object.freeze({producer,graph,outputs:Object.freeze([Object.freeze({path:output.path,owner:output.owner})])});
}
