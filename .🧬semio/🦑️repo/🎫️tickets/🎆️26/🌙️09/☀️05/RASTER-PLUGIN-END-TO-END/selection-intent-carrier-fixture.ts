import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";

const rows=await Bun.file(new URL("./selection-intent-carrier.fixture.json",import.meta.url)).json();
const check=new Ajv2020().compile({type:"array",minItems:9,items:{type:"object",additionalProperties:false,required:["name","source","operation","generation","intent","drop","take"],properties:{name:{type:"string"},source:{enum:["same","foreign"]},operation:{enum:["same","foreign"]},generation:{enum:["same","foreign"]},intent:{enum:["same","missing","changed","foreign","retired"]},drop:{type:"boolean"},take:{type:"boolean"},takeAgain:{const:false}}}});assert(check(rows));
const db=new Database(":memory:");db.run("create table cases(name text,source text,operation text,generation text,intent text,dropped integer,take_value integer)");const put=db.prepare("insert into cases values (?,?,?,?,?,?,?)");for(const row of rows)put.run(row.name,row.source,row.operation,row.generation,row.intent,+row.drop,+row.take);
assert.deepEqual(db.query("select name from cases where take_value != (source='same' and operation='same' and generation='same' and intent='same' and dropped=0)").all(),[]);db.close();
console.log(`AJV + SQLite checked ${rows.length} neutral vectors; carrier not executed`);
