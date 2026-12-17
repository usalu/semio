import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {PassThrough} from "node:stream";
import {serveWarmMcpGateway} from "../🟦️.ts";
import fixture from "./version-ingress.json" with {type:"json"};
test("warm wire refuses wrong JSON-RPC version before dispatch",async()=>{
 const input=new PassThrough(),output=new PassThrough(),frames:unknown[]=[];let text="";output.on("data",chunk=>{text+=String(chunk);for(;;){const end=text.indexOf("\n");if(end<0)break;frames.push(JSON.parse(text.slice(0,end)));text=text.slice(end+1)}});
 const served=serveWarmMcpGateway({stage:async()=>new Promise<number>(()=>{}),command:()=>{throw Error("unexpected child")},args:[],cwd:process.cwd(),env:process.env,input,output});
 for(const row of fixture.requests)input.write(JSON.stringify(row)+"\n");await new Promise<void>(resolve=>setImmediate(resolve));input.end();expect(await served).toBe(0);expect(frames).toEqual(fixture.responses);
 using db=new Database(":memory:");expect(db.query("select count(*) as count from json_each(?1) where json_type(value, ?2) is not null").get(JSON.stringify(fixture.requests),"$.id")).toEqual({count:fixture.responses.length});
});


test("wrong-version cancellation cannot cancel a queued real discovery",async()=>{
 const input=new PassThrough(),output=new PassThrough(),ready=Promise.withResolvers<void>(),answer=Promise.withResolvers<any>();let text="";output.on("data",chunk=>{text+=String(chunk);for(;;){const end=text.indexOf("\n");if(end<0)break;const frame=JSON.parse(text.slice(0,end));text=text.slice(end+1);if(frame.id===8)answer.resolve(frame)}});
 const peer=`const lines=require("node:readline").createInterface({input:process.stdin});lines.on("line",line=>{const frame=JSON.parse(line);if(frame.id!==undefined)console.log(JSON.stringify({jsonrpc:"2.0",id:frame.id,result:{ok:true}}));});`;
 const served=serveWarmMcpGateway({stage:async()=>{await ready.promise;return 0},command:()=>process.execPath,args:["--eval",peer],cwd:process.cwd(),env:process.env,input,output});
 try{input.write(JSON.stringify({jsonrpc:"2.0",id:8,method:"server/discover",params:{}})+"\n");input.write(JSON.stringify({jsonrpc:"1.0",method:"notifications/cancelled",params:{requestId:8}})+"\n");await new Promise<void>(resolve=>setImmediate(resolve));ready.resolve();expect(await answer.promise).toEqual({jsonrpc:"2.0",id:8,result:{ok:true}});}finally{input.end();ready.resolve();expect(await served).toBe(0)}
});


test("explicit null request ID survives the real child route",async()=>{
 const input=new PassThrough(),output=new PassThrough(),answer=Promise.withResolvers<any>();let text="";output.on("data",chunk=>{text+=String(chunk);for(;;){const end=text.indexOf("\n");if(end<0)break;const frame=JSON.parse(text.slice(0,end));text=text.slice(end+1);if(frame.id===null)answer.resolve(frame)}});
 const peer=`const lines=require("node:readline").createInterface({input:process.stdin});lines.on("line",line=>{const frame=JSON.parse(line);if("id" in frame)console.log(JSON.stringify({jsonrpc:"2.0",id:frame.id,result:{ok:true}}));});`;
 const served=serveWarmMcpGateway({stage:async()=>0,command:()=>process.execPath,args:["--eval",peer],cwd:process.cwd(),env:process.env,input,output});
 try{input.write(JSON.stringify({jsonrpc:"2.0",id:null,method:"server/discover",params:{}})+"\n");expect(await answer.promise).toEqual({jsonrpc:"2.0",id:null,result:{ok:true}})}finally{input.end();expect(await served).toBe(0)}
});
