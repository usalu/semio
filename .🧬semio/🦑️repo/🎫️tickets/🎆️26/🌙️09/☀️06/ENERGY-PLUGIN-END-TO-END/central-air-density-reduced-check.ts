import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const dir=import.meta.dir,rows=JSON.parse(readFileSync(dir+"/central-air-density-reduced.json","utf8")),schema=JSON.parse(readFileSync(dir+"/central-air-density-reduced.schema.json","utf8"));
assert.ok(new Ajv({strict:true}).validate(schema,rows));
const db=new Database(":memory:");
for(const row of rows){const sql=db.query("select case when ?1=0 or 1-2.25577e-5*?2<=0 then null else 101325*pow(1-2.25577e-5*?2,5.2559)/(287.055*293.15) end as density, case when ?1>0 then 1 else 0 end as calls").get(row.designs,row.elevation_m) as {density:number|null;calls:number};assert.equal(sql.calls,row.calls);if(row.density===null)assert.equal(sql.density,null);else assert.ok(Math.abs(sql.density!-row.density)<1e-10,row.name);}
db.close();assert.equal(rows[3].density,rows[4].density);console.log("PASS: five reduced ASCII cases against Ajv, SQLite math and weather-pressure independence");
