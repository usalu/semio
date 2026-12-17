import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {compilerChargeReceiptMatchesV1} from "../🟦️.ts";
import schema from "../../../../../🏗️compiler/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./single-compiler.json" with {type:"json"};

test("one compiler charge requires its exact original receipt",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try{const sql=db.query("SELECT ?1=?2 AND ?3=?4 AND ?5=?6 AS matches");for(const row of fixture.cases){expect(validate(row.receipt),row.name).toBe(true);const oracle=sql.get(row.receipt.allocation,fixture.allocation.id,row.receipt.owner,fixture.allocation.owner,row.receipt.bytes,fixture.allocation.bytes) as {matches:number};expect(Boolean(oracle.matches),row.name).toBe(row.expected);expect(compilerChargeReceiptMatchesV1(row.receipt,fixture.allocation),row.name).toBe(row.expected);}}finally{db.close();}
});
