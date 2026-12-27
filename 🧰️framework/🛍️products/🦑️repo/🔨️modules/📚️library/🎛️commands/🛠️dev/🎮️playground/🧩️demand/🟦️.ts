import {createServer,type IncomingMessage,type ServerResponse} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseDevV1 } from "../../📖️texts/🟦️.ts";

export type ComponentDemandChannelV1=Readonly<{name:string;endpoint:string;secret:string}>;
type Flight={controller:AbortController;work:Promise<void>;clients:number};
const protocol=schema.definitions.Protocol.const;

async function readRequest(request:IncomingMessage):Promise<unknown>{
 const chunks:Buffer[]=[];let size=0;
 for await(const part of request){const chunk=Buffer.from(part);size+=chunk.length;if(size>protocol.maximumRequestBytes)throw refuseDevV1("invalid","playground.bounded-component-request-required");chunks.push(chunk);}
 return JSON.parse(Buffer.concat(chunks).toString("utf8"));
}

/** 🌐️ Owns an authenticated bounded component transport through its callback and all admitted flights. */
export async function withComponentDemandTransportV1<T>(revision:string,ids:readonly string[],produce:(id:string,signal:AbortSignal)=>Promise<void>,body:(channel:ComponentDemandChannelV1)=>Promise<T>):Promise<T>{
 const declared=new Set(ids);if(declared.size!==ids.length||validateJsonSchemaSubset(schema,{version:1,id:"x",revision}).length||ids.some(id=>validateJsonSchemaSubset(schema,{version:1,id,revision}).length))throw refuseDevV1("invalid","playground.unique-declared-component-ids-required");
 const secret=randomBytes(32).toString("hex"),pending=new Set<Promise<void>>(),flights=new Map<string,Flight>();let accepting=true;
 const respond=async(request:IncomingMessage,response:ServerResponse)=>{
  const supplied=request.headers[protocol.header];if(request.method!=="POST"||request.url!==protocol.path||typeof supplied!=="string"||!/^[0-9a-f]{64}$/u.test(supplied)||!timingSafeEqual(Buffer.from(supplied),Buffer.from(secret))){request.resume();response.writeHead(403);response.end();return;}
  let value:unknown;try{value=await readRequest(request);}catch{response.writeHead(400);response.end();return;}
  if(validateJsonSchemaSubset(schema,value).length){response.writeHead(400);response.end();return;}
  if(response.destroyed)return;const requestValue=value as {id:string;revision:string};if(requestValue.revision!==revision){response.writeHead(409);response.end();return;}const id=requestValue.id;if(!declared.has(id)){response.writeHead(404);response.end();return;}
  let flight=flights.get(id);if(!flight){const controller=new AbortController();const work=Promise.resolve().then(()=>produce(id,controller.signal));flight={controller,work,clients:0};flights.set(id,flight);const own=flight;void work.then(()=>{if(flights.get(id)===own)flights.delete(id);},()=>{if(flights.get(id)===own)flights.delete(id);});}
  const active=flight;active.clients++;let joined=true;const leave=()=>{if(!joined)return;joined=false;if(--active.clients===0&&!active.controller.signal.aborted)active.controller.abort(refuseDevV1("failed","playground.component-demand-disconnected"));};response.once("close",leave);
  try{await active.work;if(!response.destroyed){response.writeHead(204);response.end();}}catch{if(!response.destroyed){response.writeHead(503);response.end();}}finally{response.off("close",leave);leave();}
 };
 const server=createServer({maxHeaderSize:protocol.maximumHeaderBytes},(request,response)=>{if(!accepting||pending.size>=protocol.maximumPending){response.writeHead(503);response.end();return;}const work=respond(request,response).catch(()=>{if(!response.headersSent){response.writeHead(503);response.end();}else response.destroy();});pending.add(work);void work.then(()=>pending.delete(work));});
 server.maxConnections=protocol.maximumConnections;server.headersTimeout=protocol.requestMilliseconds;server.requestTimeout=protocol.requestMilliseconds;server.on("clientError",(_error,socket)=>socket.destroy());
 await new Promise<void>((resolve,reject)=>{server.once("error",reject);server.listen(0,"127.0.0.1",()=>{server.off("error",reject);resolve();});});
 const address=server.address();if(!address||typeof address==="string")throw refuseDevV1("invalid","playground.actual-loopback-listener-required");
 try{return await body(Object.freeze({name:protocol.name,endpoint:`http://127.0.0.1:${address.port}${protocol.path}`,secret}));}finally{accepting=false;for(const flight of flights.values())flight.controller.abort(refuseDevV1("failed","playground.component-demand-service-stopped"));const closed=new Promise<void>((resolve,reject)=>server.close(error=>error?reject(error):resolve()));server.closeAllConnections();while(pending.size)await Promise.allSettled([...pending]);await closed;}
}

