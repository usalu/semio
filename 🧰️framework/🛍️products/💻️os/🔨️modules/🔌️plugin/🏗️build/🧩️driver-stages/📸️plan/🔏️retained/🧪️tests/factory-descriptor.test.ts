import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {requireMatchingRetainedFactoryDescriptorV1} from "../🟦️.ts";
import fixture from "./factory-descriptor.json" with {type:"json"};
test("release factory group must equal both canonical descriptor bytes",()=>{
 const db=new Database(":memory:"),encode=(s:string)=>new TextEncoder().encode(s),schema={type:"object",required:["version","expected","cases"],additionalProperties:false,properties:{version:{const:1},expected:{type:"object"},cases:{type:"array"}}};
 try{expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const oracle=Boolean(db.query("select ?1=?2 and ?3=?4").values(row.json,fixture.expected.json,row.pack,fixture.expected.pack)[0]![0]);let accepted=true;try{requireMatchingRetainedFactoryDescriptorV1({jsonBytes:encode(row.json),packBytes:encode(row.pack)},{jsonBytes:encode(fixture.expected.json),packBytes:encode(fixture.expected.pack)});}catch{accepted=false;}expect(accepted,row.name).toBe(oracle);expect(oracle).toBe(row.accept);}}finally{db.close();}
});
