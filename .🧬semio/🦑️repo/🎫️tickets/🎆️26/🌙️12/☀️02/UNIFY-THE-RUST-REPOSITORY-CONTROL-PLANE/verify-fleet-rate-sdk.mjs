import assert from "node:assert/strict";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const [binary,root]=process.argv.slice(2);
const env={...process.env,SEMIO_LANGUAGE:"en"};
for(const key of ["SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_TICKET_FOLDER"])delete env[key];
const client=new Client({name:"native-fleet-rates-observation",version:"1.0.0"});
try {
 await client.connect(new StdioClientTransport({command:binary,args:["mcp","--repo",root],cwd:root,env,stderr:"pipe"}));
 const result=await client.callTool({name:"fleet_status",arguments:{section:"rates",language:"en"}});
 assert.equal(result.isError??false,false,JSON.stringify(result.content));
 const objects=result.structuredContent===undefined?result.content.flatMap(item=>{
  try{return [JSON.parse(item.text)];}catch{return [];}
 }):[result.structuredContent];
 const rates=objects.flatMap(item=>[item,item.result,item.data,item.output]).find(item=>item?.sections?.rates)?.sections.rates;
 assert.ok(rates,JSON.stringify(result).slice(0,800));
 const names=Object.keys(rates.origins);
 assert.ok(names.length>0);
 const totals={};
 for(const entries of Object.values(rates.origins))for(const [id,counts] of Object.entries(entries)){
  totals[id]=counts.map((count,i)=>count+(totals[id]?.[i]??0));
 }
 assert.deepEqual(totals,rates.fleet);
 console.log(JSON.stringify({version:1,origins:names.length,metrics:Object.keys(totals).length}));
} finally { await client.close(); }
