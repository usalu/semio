import {readFileSync,writeFileSync} from "node:fs";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests";
const fixture=`${root}/🧫️fixtures/🔣️.json`;
let text=readFileSync(fixture,"utf8");if(!text.includes('    "air_system_designs",'))text=text.replace('    "air_loops",','    "air_loops",\n    "air_system_designs",');writeFileSync(fixture,text);
const cells=`${root}/🧫️fixtures/📏️cells/🔣️.json`,corpus=JSON.parse(readFileSync(cells,"utf8"));
const names=["energy_air_system_design","energy_air_system_heating","energy_air_system_cooling","energy_air_system_economizer","energy_air_system_terminal","energy_air_system_terminal_reheat"];
for(const entry of corpus.cases){for(const table of names)if(!entry.tables.some((row:{table:string})=>row.table===table))entry.tables.push({table,rows:0,semanticBytes:0});for(const row of entry.tables)if((row.table==="energy_structure_child"&&row.semanticBytes===53)||(row.table==="energy_zones_child"&&row.semanticBytes===41)){row.semanticBytes-=2;entry.semanticBytes-=2;}entry.tables.sort((a:{table:string},b:{table:string})=>a.table<b.table?-1:a.table>b.table?1:0)}
writeFileSync(cells,JSON.stringify(corpus,null,2)+"\n");
