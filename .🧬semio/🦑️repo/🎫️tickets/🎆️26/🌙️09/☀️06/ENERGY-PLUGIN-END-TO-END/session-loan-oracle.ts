import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const root=process.cwd(),fixture=JSON.parse(readFileSync(`${root}/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧪️tests/🎟️source/🔣️.json`,"utf8")),schema=JSON.parse(readFileSync(`${import.meta.dir}/session-loan-fixture.schema.json`,"utf8")),validate=new Ajv2020().compile(schema);if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
const sql=new Database(":memory:").query("select min(?1,?2) as offered, ?1-?3 as remaining, ?3<=min(?1,?2) as valid");
for(const [i,row] of fixture.loans.entries()){const got=sql.get(row.parentFuel,row.requestedFuel,row.spentFuel) as {offered:number;remaining:number;valid:number};if(!got.valid||got.remaining!==row.remainingFuel)throw Error(`loan ${i}`);console.log(`loan ${i}: offered ${got.offered}, remaining ${got.remaining} PASS`)}
