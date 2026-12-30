import {readFileSync,writeFileSync} from "node:fs";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
for(const [path,replacements] of [
 [`${root}/📸️snapshot/⚡️model/🟦️.ts`,[["air_loops:EnergyAirLoop[];plant_loops:","air_loops:EnergyAirLoop[];air_system_designs:EnergyAirSystemDesign[];plant_loops:"]]],
 [`${root}/🔺️diff/🧊️reference/🟦️.ts`,[["EnergyAdjacencyPair,EnergyAirLoop,", "EnergyAdjacencyPair,EnergyAirLoop,EnergyAirSystemDesign,"],["air_loops?:EnergyRows<EnergyAirLoop,number,EnergyAirLoopPatch>; plant_loops?:", "air_loops?:EnergyRows<EnergyAirLoop,number,EnergyAirLoopPatch>; air_system_designs?:EnergyAirSystemDesign[]; plant_loops?:"]]],
] as const){let text=readFileSync(path,"utf8");for(const [before,after] of replacements){if(!text.includes(before))throw new Error(`Missing ${before}`);text=text.replace(before,after);}writeFileSync(path,text);}
