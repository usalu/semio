import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import vectors from "./vectors.json" with {type:"json"};
import {sameGraphProjectionBindingV1} from "../🟦️.ts";

test("graph projection binds every source, graph and task field",()=>{
 const field={type:"object",additionalProperties:false,required:["graphPath","graphDigest","sourceRoot","sourceDigest","sourceHolder","taskId","leaseDirectory"],properties:Object.fromEntries(["graphPath","graphDigest","sourceRoot","sourceDigest","sourceHolder","taskId","leaseDirectory"].map(key=>[key,{type:"string"}]))},validate=new Ajv().compile(field),db=new Database(":memory:");
 try{for(const row of vectors){expect(validate(row.expected)).toBe(true);expect(validate(row.actual)).toBe(true);const oracle=db.query("select json(?1)=json(?2) as same").get(JSON.stringify(row.expected),JSON.stringify(row.actual)) as {same:number};expect(Boolean(oracle.same)).toBe(row.accepted);expect(sameGraphProjectionBindingV1(row.expected,row.actual)).toBe(row.accepted)}}finally{db.close()}
});
