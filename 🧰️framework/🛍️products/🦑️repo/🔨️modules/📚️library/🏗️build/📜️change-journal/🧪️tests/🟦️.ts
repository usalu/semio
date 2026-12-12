import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {snapshotJournalExplicitlyDisabledV1} from "../🟦️.ts";
import vectors from "./attestation.json";

test("only the matching local replica explicitly disabled denies its journal",()=>{
 const validate=new Ajv({strict:true}).compile({type:"object",required:["id","origin","attestation","blocked"],additionalProperties:false,properties:{id:{type:"string"},origin:{type:"string"},attestation:{type:["object","null"]},blocked:{type:"boolean"}}});
 using db=new Database(":memory:");
 const query=db.query("SELECT json_extract(?1, '$.version')=1 AND json_extract(?1, '$.originId')=?2 AND json_type(?1, '$.sync')='false' AS blocked");
 for(const row of vectors){expect(validate(row),row.id).toBe(true);const expected=(query.get(JSON.stringify(row.attestation),row.origin) as {blocked:number|null}).blocked===1;expect(expected,row.id).toBe(row.blocked);expect(snapshotJournalExplicitlyDisabledV1(row.origin,row.attestation),row.id).toBe(expected);}
});
