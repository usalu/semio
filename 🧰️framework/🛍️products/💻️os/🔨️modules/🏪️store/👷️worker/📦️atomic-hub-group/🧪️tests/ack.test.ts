import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./ack.json" with {type:"json"};
import {atomicHubAckDispositionV1} from "../🟦️.ts";

test("atomic receipt retires only on durable accepted or an exact rejection",()=>{const schema={type:"array",items:{type:"object",additionalProperties:false,required:["name","stages","expected"],properties:{name:{type:"string"},stages:{type:"array"},expected:{enum:["accepted","rejected","pending"]}}}};expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const row of rows){const applied=row.stages.filter(x=>typeof x==="object"&&x!==null&&"Applied" in x),outcome=applied.length===1?(applied[0] as any).Applied.outcome:null,rejected=typeof outcome==="object"&&outcome!==null&&"Rejected" in outcome,persisted=row.stages.includes("Persisted" as never);const oracle=(db.query("select case when ? != 1 then ? when ? then ? when ? and ? then ? else ? end as result").get(applied.length,"pending",rejected?1:0,"rejected",outcome==="Accepted"?1:0,persisted?1:0,"accepted","pending") as {result:string}).result;expect(oracle,row.name).toBe(row.expected);expect(atomicHubAckDispositionV1(row.stages as any),row.name).toBe(row.expected);}}finally{db.close();}});
