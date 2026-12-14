import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./handoff.json" with {type:"json"};
import {automaticRustReclaimSourceCandidateV1} from "../../../../📸️snapshot/🚪️door/🟦️.ts";
import {isRustReclaimOriginalSelectionV1} from "../../🎯️selector/🟦️.ts";
import {requireRustReclaimDispatchV1} from "../../🟦️.ts";

test("exact reclaim selection and native dispatch agree with SQLite",()=>{
 const validate=new Ajv().compile({type:"object",required:["version","cases"],properties:{sourceCases:{type:"array"},version:{const:1},cases:{type:"array",items:{type:"object",required:["name","selection","resolved","plan","required","admit"],properties:{name:{type:"string"},selection:{type:"array",items:{type:"string"}},resolved:{type:"array",items:{type:"string"}},plan:{type:"boolean"},required:{type:"boolean"},admit:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false});
 expect(validate(cases)).toBe(true);const db=new Database(":memory:");
 try{for(const row of cases.cases){const oracle=db.query("SELECT json_array_length(?1)=3 AND json_extract(?1,'$[0]')='repo' AND json_extract(?1,'$[1]')='run' AND json_extract(?1,'$[2]')='repo-cache-reset:cache-reclaim-rust' AS required").get(JSON.stringify(row.selection)) as {required:number};expect(Boolean(oracle.required),row.name).toBe(row.required);expect(isRustReclaimOriginalSelectionV1(row.selection),row.name).toBe(row.required);const plan=row.plan?{kind:"cache-image",target:{operation:"reclaim",profile:"rust"},owner:"/owner"} as const:undefined;let admitted=true;try{requireRustReclaimDispatchV1(row.selection,row.resolved,plan);}catch{admitted=false;}expect(admitted,row.name).toBe(row.admit);}}finally{db.close();}
});

test("only the default digest request is a source candidate",()=>{for(const row of cases.sourceCases)expect(automaticRustReclaimSourceCandidateV1(row.typed,row.operation,row.environment,row.ports as {source?:"live"|"snapshot";pin?:string}),row.name).toBe(row.candidate);});
