import {rustReadCratesV1} from "../H304/proof/rc/🧭️ownership/🟦️.ts";
const crates=rustReadCratesV1(process.argv[2]!);for(const row of crates.values())if(process.argv.slice(3).includes(row.name))console.log(row.name,"=>",JSON.stringify(row.workspace));
