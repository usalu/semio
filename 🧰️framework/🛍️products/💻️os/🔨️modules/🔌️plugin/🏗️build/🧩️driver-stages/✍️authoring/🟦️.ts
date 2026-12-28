import {isAbsolute,resolve} from "node:path";
import discovery from "../../../📇️registry/🔎️discovery/🧬️schema/🔣️.json" with {type:"json"};

export type DescribeOwnerRequestV1=Readonly<{version:1;workspace:string;repositoryRoot:string;originalRoot:string;sourceRoot:string;mode:"release";manifest:string;cratePath:string;pluginId:string}>;
const idPattern=new RegExp(discovery.$defs.ComponentSourceOwnerV1.properties.pluginId.pattern,"u");
const relativePath=(value:unknown):value is string=>typeof value==="string"&&value.length>0&&value.split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!/[\\:\u0000-\u001f\u007f]/u.test(part));

/** 🧩️ Selects the single authored release component for the existing browser descriptor command. */
export function describeOwnerArgumentsV1(value:unknown):readonly string[]{
 if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Exact descriptor owner request required");
 const row=value as Record<string,unknown>,keys=["version","workspace","repositoryRoot","originalRoot","sourceRoot","mode","manifest","cratePath","pluginId"];
 if(Object.keys(row).length!==keys.length||keys.some(key=>!Object.hasOwn(row,key))||row.version!==1||row.mode!=="release"||typeof row.workspace!=="string"||!isAbsolute(row.workspace)||resolve(row.workspace)!==row.workspace||row.repositoryRoot!==row.workspace||row.originalRoot!==row.workspace||row.sourceRoot!==row.workspace||!relativePath(row.cratePath)||!relativePath(row.manifest)||row.manifest!==row.cratePath+"/Cargo.toml"||typeof row.pluginId!=="string"||!idPattern.test(row.pluginId))throw Error("Exact live release component owner required");
 return Object.freeze(["describe",row.pluginId,"--profile","release","--facet","browser"]);
}
