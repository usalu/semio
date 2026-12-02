import {createServer,type IncomingMessage,type ServerResponse} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {once} from "node:events";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import wire from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "./🧬️schema/🔣️.json" with {type:"json"};

type CheckedFile = Readonly<{bytes:number;read(signal:AbortSignal,send:(chunk:Uint8Array)=>Promise<void>):Promise<void>}>;
type Owner = <T>(name:string,signal:AbortSignal,body:(file:CheckedFile)=>Promise<T>)=>Promise<T>;
type Channel = Readonly<{name:string;endpoint:string;secret:string}>;

async function requestData(request:IncomingMessage):Promise<unknown>{
  const chunks:Buffer[]=[];
  let bytes=0;
  for await(const part of request){
    const chunk=Buffer.from(part);
    bytes+=chunk.length;
    if(bytes>policy.maximumRequestBytes)throw Error("Bounded lazy engine request required");
    chunks.push(chunk);
  }
  return JSON.parse(Buffer.concat(chunks).toString("utf8"));
}

/** 🌐️ Owns a bounded authenticated loopback channel until its callback and requests settle. */
export async function withLazyEngineServiceV1<T>(owner:Owner,body:(channel:Channel)=>Promise<T>):Promise<T>{
  if(typeof owner!=="function"||typeof body!=="function")throw Error("Actual lazy engine owner required");
  const protocol=wire.definitions.Protocol.const,secret=randomBytes(32).toString("hex"),pending=new Set<Promise<void>>();
  let accepting=true;
  const respond=async(request:IncomingMessage,response:ServerResponse):Promise<void>=>{
    const supplied=request.headers[protocol.header];
    const valid=typeof supplied==="string"&&/^[0-9a-f]{64}$/u.test(supplied)&&timingSafeEqual(Buffer.from(supplied),Buffer.from(secret));
    if(request.method!=="POST"||request.url!=="/engine"||!valid){response.writeHead(403);response.end();return;}
    let data:unknown;
    try{data=await requestData(request);}catch{response.writeHead(400);response.end();return;}
    if(validateJsonSchemaSubset(wire,data).length){response.writeHead(400);response.end();return;}
    const controller=new AbortController(),close=()=>{if(!response.writableEnded)controller.abort(Error("Lazy engine client disconnected"));};
    response.once("close",close);
    try{
      await owner((data as{file:string}).file,controller.signal,async file=>{
        if(!Number.isSafeInteger(file.bytes)||file.bytes<0||file.bytes>protocol.maximumBytes)throw Error("Bounded checked response required");
        response.writeHead(200,{"content-type":"application/octet-stream","content-length":String(file.bytes),"cache-control":"no-store"});
        await file.read(controller.signal,async chunk=>{if(!response.write(chunk))await once(response,"drain",{signal:controller.signal});});
        response.end();
      });
    }finally{response.off("close",close);}
  };
  const server=createServer({maxHeaderSize:policy.maximumHeaderBytes},(request,response)=>{
    if(!accepting||pending.size>=policy.maximumPending){response.writeHead(503);response.end();return;}
    const work=respond(request,response).catch(()=>{if(!response.headersSent){response.writeHead(503);response.end();}else response.destroy();});
    pending.add(work);
    void work.finally(()=>pending.delete(work));
  });
  server.maxConnections=policy.maximumConnections;
  server.headersTimeout=policy.maximumRequestMilliseconds;
  server.requestTimeout=policy.maximumRequestMilliseconds;
  server.on("clientError",(_error,socket)=>socket.destroy());
  await new Promise<void>((resolve,reject)=>{server.once("error",reject);server.listen(0,"127.0.0.1",()=>{server.off("error",reject);resolve();});});
  const address=server.address();
  if(!address||typeof address==="string")throw Error("Actual loopback listener required");
  const channel=Object.freeze({name:protocol.channel,endpoint:`http://127.0.0.1:${address.port}/engine`,secret});
  try{return await body(channel);}finally{
    accepting=false;
    const closed=new Promise<void>((resolve,reject)=>server.close(error=>error?reject(error):resolve()));
    server.closeAllConnections();
    while(pending.size)await Promise.allSettled([...pending]);
    await closed;
  }
}
