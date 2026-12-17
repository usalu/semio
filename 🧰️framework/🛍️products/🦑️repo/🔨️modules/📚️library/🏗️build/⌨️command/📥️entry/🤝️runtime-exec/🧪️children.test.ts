import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./🔣️children.json";
import fixture from "./🧫️children.json";
import {createHeldBuildChildRequestsV1} from "./🟦️children.ts";

test("held child request requires bounded controls and exact issuer selection",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try{for(const row of fixture.cases){const nonce="a".repeat(32),frame={...row.frame,nonce},exact=(db.query("select exists(select 1 from json_each(?) where value=json(?)) ok").get(JSON.stringify(row.approved),JSON.stringify(frame.argv)) as {ok:number}).ok===1,oracle=validate(frame)&&exact,read=createHeldBuildChildRequestsV1(nonce,row.approved);expect(oracle).toBe(row.valid);if(oracle){expect(()=>read({...frame,nonce:"b".repeat(32)})).toThrow();expect(read(frame)).toEqual(frame);expect(()=>read(frame)).toThrow();expect(()=>read({...frame,id:2})).toThrow();const other=[...frame.argv];other[3]="@example/pdf:build";const distinct=createHeldBuildChildRequestsV1(nonce,[frame.argv,other]);distinct(frame);expect(()=>distinct({...frame,argv:other})).toThrow();}else expect(()=>read(frame)).toThrow();}}finally{db.close();}
});
