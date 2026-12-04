/** 🔎️ Invalid admissions name only the operation and trusted launch candidates. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {admissionDiagnosticV1} from "../../🔎️diagnostic/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {createConnection} from "node:net";

test("diagnostics keep request data out and retain launch candidates",()=>{
 const valid=new Ajv({strict:true,allowUnionTypes:true}).compile(fixture.schema);
 for(const row of fixture.cases){expect(valid(row),row.kind).toBe(true);expect(admissionDiagnosticV1(row.kind,{scheduler:row.scheduler,wrapper:row.wrapper})).toBe(row.expected);}
});

test("a refused probe reports its kind and spawn candidates",async()=>{
 const {startAdmissionBrokerV1}=await import("../../🟦️.ts"),request={...requests.requests.valid[0],op:"probe"};delete (request as {emitsLink?:boolean}).emitsLink;
 const validate=new Ajv({strict:true,allowUnionTypes:true}).addSchema(schema).getSchema(`${schema.$id}#/definitions/AdmitRequestV1`)!;
 expect(validate({...request,op:"admit"})).toBe(false);
 const lines:string[]=[],original=console.error,broker=await startAdmissionBrokerV1({physicalBytes:1073741824,reserveBytes:0,history:new Map(),diagnosticLaunch:()=>({scheduler:"/scheduler",wrapper:"rustc-wrapper-abc"})});
 try{console.error=(...values)=>{lines.push(values.join(" "));};await new Promise<void>((done,fail)=>{const socket=createConnection(broker.endpoint);socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));socket.on("close",()=>done());socket.on("error",fail);});expect(lines.some(line=>line.includes('kind=probe scheduler="/scheduler" wrapper="rustc-wrapper-abc"'))).toBe(true);}finally{console.error=original;await broker.close();}
},10000);
