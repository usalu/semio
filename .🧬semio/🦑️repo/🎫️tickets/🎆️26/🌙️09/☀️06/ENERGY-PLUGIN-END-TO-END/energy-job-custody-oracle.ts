import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));
const data=read("energy-job-custody.fixture.json"),valid=new Ajv2020().compile(read("energy-job-custody.fixture.schema.json"));if(!valid(data))throw Error(JSON.stringify(valid.errors));
const sql=new Database(":memory:").query("select ?1 = ?2 as slot_match, ?2 = ?3 as context_match");
for(const row of data.cases){const got=sql.get(row.slotOperation,row.authorityOperation,row.contextOperation) as {slot_match:number;context_match:number};if(Boolean(got.slot_match)!==row.expectedSlotMatch||Boolean(got.context_match)!==row.expectedContextMatch)throw Error(row.id);console.log(`${row.id} PASS`)}
