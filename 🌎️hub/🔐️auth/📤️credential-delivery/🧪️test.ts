import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {validateJsonSchemaSubset} from "../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import protectedSchema from "./🔣️native-protected-bootstrap.json" with {type:"json"};
import protectedCases from "./🔣️native-protected-bootstrap-test.json" with {type:"json"};
import {once} from "node:events";
import {EventEmitter} from "node:events";
import {Database} from "bun:sqlite";
import fixture from "./🔣️test.json" with {type:"json"};
import {deliverCredentialEnvelopeToChild,directChildLaunch} from "./🟦️.ts";
import {awaitNativeHubChildV1} from "../../🎛️commands/🏗️build-and-dev/🟦️.ts";

test("the native child receives one framed credential on fd3 and no inherited secret",async()=>{
 using db=new Database(":memory:");
 const childCode=`const fs=require('node:fs');let chunks=[];const stream=fs.createReadStream(null,{fd:3});stream.on('data',x=>chunks.push(x));stream.on('end',()=>{const b=Buffer.concat(chunks);let v;try{if(b.length<4||b.readUInt32BE(0)!==b.length-4)throw 0;v=JSON.parse(b.subarray(4));}catch{process.exit(2)}const ok=v.clientClass==='native'&&typeof v.capability==='string'&&v.capability.length>0&&process.env.S_LOCAL_CREDENTIAL_FD==='3'&&!process.env.SECRET_TOKEN&&process.env.RUNTIME_MARKER===process.argv[1];process.stdout.write(ok?'ok':'bad');process.exit(ok?0:3)});`;
 const envelope={...fixture},args=["-e",childCode,fixture.runtimeMarker];
 const projected=directChildLaunch(process.execPath,args,"native",{SECRET_TOKEN:"remove",RUNTIME_MARKER:fixture.runtimeMarker});
 expect(projected.args.join(" ")).not.toContain(fixture.capability);
 expect(JSON.stringify(projected.env)).not.toContain(fixture.capability);
 expect(db.query("select ?1 = 3 and ?2 is null as ok").get(projected.stdio.length-1,projected.env.SECRET_TOKEN??null)).toEqual({ok:1});
 const child=await deliverCredentialEnvelopeToChild(process.execPath,args,envelope,"native",fixture.origin,{SECRET_TOKEN:"remove",RUNTIME_MARKER:fixture.runtimeMarker});
 let output="";child.stdout!.on("data",data=>{output+=data.toString()});
 const [code]=await once(child,"close");expect(code).toBe(0);expect(output).toBe("ok");expect(envelope.capability).toBe("");
});

test("wrong class refuses before spawning and erases the supplied capability",async()=>{
 const envelope={...fixture,clientClass:"mcp"};let spawned=false;
 await expect(deliverCredentialEnvelopeToChild("unused",[],envelope,"native",fixture.origin,{}, {spawnChild:()=>{spawned=true;throw Error("unexpected")},terminateChild:()=>{}})).rejects.toThrow();
 expect(spawned).toBe(false);expect(envelope.capability).toBe("");
});

test("the retained child settles cancellation only after the actual close",async()=>{
 const child=Object.assign(new EventEmitter(),{exitCode:null,signalCode:null,pid:undefined});
 const controller=new AbortController(),reason=Error("fixture cancellation");let settled=false;
 const waiting=awaitNativeHubChildV1(child as never,{signal:controller.signal} as never).then(()=>{settled=true;},error=>{settled=true;expect(error).toBe(reason)});
 controller.abort(reason);await Promise.resolve();expect(settled).toBe(false);
 child.emit("close",null,"SIGTERM");await waiting;expect(settled).toBe(true);
});

test("the retained child preserves its failure until close",async()=>{
 const child=Object.assign(new EventEmitter(),{exitCode:null,signalCode:null,pid:undefined}),failure=Error("fixture failure");let settled=false;
 const waiting=awaitNativeHubChildV1(child as never,{signal:new AbortController().signal} as never).then(()=>{throw Error("expected refusal")},error=>{settled=true;expect(error).toBe(failure)});
 child.emit("error",failure);await Promise.resolve();expect(settled).toBe(false);
 child.emit("close",1,null);await waiting;expect(settled).toBe(true);
});

test("protected native bootstrap carries both bounded authorities only on fd3",async()=>{
 const generation={schema:"semio.native.generation-channel/v1",port:7777,capability:"a".repeat(64)};
 const envelope={...fixture,capability:"session.v1."+"b".repeat(32)+"."+"c".repeat(64)};
 const childCode=`const fs=require("node:fs");let data=fs.readFileSync(3);let v;try{if(data.length<4||data.readUInt32BE(0)!==data.length-4)throw 0;v=JSON.parse(data.subarray(4))}catch{process.exit(2)}const ok=v.schema==="semio.native.protected-bootstrap/v1"&&v.credential.clientClass==="native"&&v.credential.capability.startsWith("session.v1.")&&v.generation.port===7777&&v.generation.capability.length===64&&process.env.S_LOCAL_CREDENTIAL_FD==="3"&&process.env.SEMIO_NATIVE_GENERATION_FD==="3"&&!process.env.SECRET_TOKEN&&!JSON.stringify(process.env).includes(v.generation.capability)&&!JSON.stringify(process.env).includes(v.credential.capability)&&!process.argv.join(" ").includes(v.generation.capability)&&!process.argv.join(" ").includes(v.credential.capability);data.fill(0);process.stdout.write(ok?"ok":"bad");process.exit(ok?0:3)`;
 const child=await deliverCredentialEnvelopeToChild(process.execPath,["-e",childCode],envelope,"native",fixture.origin,{SECRET_TOKEN:"remove"},undefined,undefined,JSON.stringify(generation));
 let output="";child.stdout!.on("data",data=>{output+=data.toString()});const [code]=await once(child,"close");expect(code).toBe(0);expect(output).toBe("ok");expect(envelope.capability).toBe("");
});

test("protected bootstrap rejects malformed or non-native generation before child birth",async()=>{
 const generation={schema:"semio.native.generation-channel/v1",port:7777,capability:"a".repeat(64),extra:true};
 for(const [clientClass,value] of [["native",generation],["mcp",{schema:generation.schema,port:generation.port,capability:generation.capability}]] as const){
  const envelope={...fixture,clientClass,capability:"session.v1."+"b".repeat(32)+"."+"c".repeat(64)};let spawned=false;
  await expect(deliverCredentialEnvelopeToChild("unused",[],envelope,clientClass,fixture.origin,{}, {spawnChild:()=>{spawned=true;throw Error("unexpected")},terminateChild:()=>{}},undefined,JSON.stringify(value))).rejects.toThrow();
  expect(spawned).toBe(false);expect(envelope.capability).toBe("");
 }
});

test("protected bootstrap schema agrees with independent Ajv vectors",()=>{const oracle=new Ajv2020({strict:false}).compile(protectedSchema);for(const row of protectedCases.cases){expect(validateJsonSchemaSubset(protectedSchema,row.value).length===0,row.id).toBe(row.accepted);expect(oracle(row.value),row.id).toBe(row.accepted)}});
