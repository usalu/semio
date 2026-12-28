import {createHash} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📇️ The authored policy: which manifest of a result names its output contract, where, and how many versions behind the current one a result may be. @see ./🧬️schema/🔣️.json */
export const REMOTE_CACHE_CONTRACT_POLICY_V1=schema.policy;

/** 🔖️ The short digest under which a manifest names one version, as the unit cache writes its key components.
 * @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts */
export const outputContractDigestV1=(version:number):string=>createHash("sha256").update(JSON.stringify(String(version))).digest("hex").slice(0,schema.policy.digestCharacters);

/** 🕰️ The version a unit manifest names when it lies more than `maximumBehind` behind `current`, else `undefined`: a current or nearly current version, a newer one, a manifest that names none and a digest of no known version are never outdated.
 * @see ./🧪️tests/🔣️.json */
export function outdatedContractV1(manifest:unknown,current:number):number|undefined{
 const named=schema.policy.component.reduce<unknown>((value,key)=>typeof value==="object"&&value!==null?(value as Readonly<Record<string,unknown>>)[key]:undefined,manifest);
 if(typeof named!=="string")return undefined;
 for(let version=current-schema.policy.maximumBehind-1;version>=1;version--)if(outputContractDigestV1(version)===named)return version;
 return undefined;
}

/** 📖️ The refusal of an outdated result, English and German in one line. */
export const outdatedContractTextV1=(version:number,current:number):string=>(["en","de"] as const).map(language=>schema.texts[language].replace("{version}",String(version)).replace("{current}",String(current))).join(" / ");
