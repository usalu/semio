import schema from "./🧬️observation.json" with {type:"json"};

const pathLaw=schema.properties.paths;
const relative=new RegExp(pathLaw.items.pattern,"u");
export const observationVersion=schema.properties.version.const;

/** 📥️ Accepts only one closed cohort of portable relative paths. */
export function observationPathsV1(value:unknown):readonly string[]|undefined{
 if(!value||typeof value!=="object"||Object.keys(value).length!==2||!("version" in value)||value.version!==observationVersion||!("paths" in value)||!Array.isArray(value.paths))return undefined;
 const paths=value.paths;
 if(paths.length<pathLaw.minItems||paths.length>pathLaw.maxItems||new Set(paths).size!==paths.length)return undefined;
 return paths.every(path=>typeof path==="string"&&path.length<=pathLaw.items.maxLength&&relative.test(path)&&!/[\uD800-\uDFFF]/u.test(path))?paths:undefined;
}
