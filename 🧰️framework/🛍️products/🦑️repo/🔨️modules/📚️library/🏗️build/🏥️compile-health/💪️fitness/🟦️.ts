import {statfsSync} from "node:fs";
import {availableParallelism,homedir,loadavg} from "node:os";
import compiler from "../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json" with {type:"json"};
import {healthTextV1} from "../📖️texts/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

/** 🛑️ Why this machine takes no health jobs, in English and German. */
export type HealthUnfitV1=Readonly<{code:"disk"|"load";en:string;de:string}>;
/** 🔬️ What the fitness is judged on: the free bytes of the build volume, `undefined` when unmeasured. */
export type HealthFactsV1=Readonly<{freeBytes:number|undefined;loadPerCore:number|undefined}>;

/** 💽️ The free space below which `repo cargo` refuses to build. */
export const HEALTH_DISK_FLOOR_BYTES_V1:number=compiler.definitions.Policy.const.relief.criticalHostFreeBytes;

/** 🏋️ The five minute load per core from which a machine is too loaded to start health compiles: they belong on idle machines, and a hub that serves the fleet stays far above it. */
export const HEALTH_UNFIT_LOAD_PER_CORE_V1:number=policy.schedule.unfitLoadPerCore;

const gib=(bytes:number):string=>(bytes/2**30).toFixed(1);

/** 💪️ Judges the facts: a machine under the disk floor is unfit; and so is one at or above the load limit; an unmeasured fact holds nothing back. */
export function healthUnfitV1(facts:HealthFactsV1):HealthUnfitV1|undefined{
 const told=(code:HealthUnfitV1["code"],values:Readonly<Record<string,string>>):HealthUnfitV1=>({code,en:healthTextV1("en",`unfit.${code}`,values),de:healthTextV1("de",`unfit.${code}`,values)});
 if(facts.freeBytes!==undefined&&facts.freeBytes<HEALTH_DISK_FLOOR_BYTES_V1)return told("disk",{free:gib(facts.freeBytes),floor:gib(HEALTH_DISK_FLOOR_BYTES_V1)});
 if(facts.loadPerCore!==undefined&&facts.loadPerCore>=HEALTH_UNFIT_LOAD_PER_CORE_V1)return told("load",{load:facts.loadPerCore.toFixed(1),limit:HEALTH_UNFIT_LOAD_PER_CORE_V1.toFixed(1)});
 return undefined;
}

/** 🩻️ Reads the volume of the home directory, which holds the build images, and the load, and judges them. */
export function healthFitnessV1():HealthUnfitV1|undefined{
 let freeBytes:number|undefined;try{const volume=statfsSync(homedir());freeBytes=volume.bavail*volume.bsize;}catch{}
 const load=loadavg()[1]!;return healthUnfitV1({freeBytes,loadPerCore:load>0?load/availableParallelism():undefined});
}
