import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));
const fixture=read("ventilation-preview-fixture.json"), validate=new Ajv2020().compile(read("ventilation-preview-fixture.schema.json"));
if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
const sql=new Database(":memory:").query(`select case when ?2 > 0 then ?1 * ?5 * 3600 / ?2 end ach, case when ?4 > 0 then ?1 * ?5 * ?3 / ?4 end watts`);
for(const row of fixture.cases){const got=sql.get(row.flow,row.volume,row.pressure,row.efficiency,row.fraction) as {ach:number|null;watts:number|null};for(const key of ["ach","watts"] as const){if(row[key]===null?got[key]!==null:got[key]===null||Math.abs(row[key]-got[key]!)>1e-9)throw Error(`${row.name} ${key}`)}console.log(`${row.name} PASS`)}
