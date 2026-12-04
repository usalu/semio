/** 📋️ Names the producer Source roster shared by full inference and capture-only readers. */
import {fileURLToPath} from "node:url";
import sections from "../🧬️schema/🔣️.json" with {type:"json"};
import {sep} from "node:path";
import materials from "../../../🔐️authority/📋️sources/🔣️.json" with{type:"json"};

export const COMPONENT_ROSTER_PATH_V1="./"+materials.producer.components;
export const COMPONENT_KERNEL_PATH_V1="./"+materials.producer.kernel;

/** 🗂️ Locates the implementation entry, revision kernel, roster and each declared component in original order. */
export function producerComponentSourceFilesV1(entry,roster,managerFiles){
  return [entry,new URL(COMPONENT_KERNEL_PATH_V1,entry),new URL(COMPONENT_ROSTER_PATH_V1,entry),...roster.map(row=>new URL(row.path,entry))].map(url=>fileURLToPath(url)).concat(managerFiles);
}

/** ✂️ Projects the authored ignored policy sections through the same revision rule for both readers. */
export const ignoredImplementationSectionsV1=local=>sections.definitions.Sections.const.files[local.split(sep).join("/")];

/** 🧬️ Names the remaining coordinate and policy Source admitted by the producer. */
export const implementationAuthorityFilesV1=()=>[...materials.producerAdditional];
