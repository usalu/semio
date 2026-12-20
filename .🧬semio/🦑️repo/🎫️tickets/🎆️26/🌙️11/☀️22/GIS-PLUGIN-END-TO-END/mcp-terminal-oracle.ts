import {createRequire} from "node:module";
import {openSync,readFileSync,closeSync,unlinkSync} from "node:fs";
import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../.."),require=createRequire(root+"/package.json"),Ajv=require("ajv");
const base="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/";
const {BoundedDiagnosticsV1}=await import(resolve(root,base+"🟦️.ts"));
const rows=JSON.parse(readFileSync(resolve(root,base+"🧪️tests/diagnostics-terminal.json"),"utf8"));
const validate=new Ajv().compile({type:"object",required:["cargoExit"],additionalProperties:false,properties:{cargoExit:{type:"object",required:["code","signal"],additionalProperties:false,properties:{code:{type:["integer","null"]},signal:{type:["string","null"]}}}}});
const path=resolve(import.meta.dir,"🗑️generated/mcp-terminal-oracle.log");
try{for(const row of rows){const fd=openSync(path,"w"),d=new BoundedDiagnosticsV1(fd,()=>{},0,1,1);d.line("long output");d.processExit(row.code,row.signal);d.persistExit();closeSync(fd);const actual=JSON.parse(readFileSync(path,"utf8").trim().split("\n").at(-1)!);if(!validate(actual)||JSON.stringify(actual.cargoExit)!==JSON.stringify(row))throw Error(JSON.stringify(validate.errors));}console.log("Ajv validates all three actual terminal records");}finally{unlinkSync(path)}
