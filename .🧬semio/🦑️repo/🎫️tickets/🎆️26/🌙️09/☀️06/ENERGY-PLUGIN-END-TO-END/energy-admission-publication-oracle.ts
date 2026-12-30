import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));const data=read("energy-admission-publication.fixture.json"),valid=new Ajv2020().compile(read("energy-admission-publication.fixture.schema.json"));if(!valid(data))throw Error(JSON.stringify(valid.errors));
const sql=new Database(":memory:").query("select (?1 and ?2 and not ?3 and ?4) as moved, case when (?1 and ?2 and not ?3 and ?4) then ?5 else 'enabled' end as policy");
for(const row of data.cases){const got=sql.get(+row.ready,+row.sameSource,+row.cancelled,+row.funded,row.choice) as {moved:number;policy:string};if(Boolean(got.moved)!==row.moved||got.policy!==row.remainingPolicy)throw Error(row.id);console.log(`${row.id} PASS`)}
