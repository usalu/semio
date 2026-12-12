import {createServer} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {validateJsonSchemaSubset} from "__VALIDATOR__";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📨️ Retains a private one-shot acknowledgment endpoint until the original owner ends its handover. */
export async function withBrowserSuccessorAckV1<T>(original:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>,expected:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>,signal:AbortSignal,recheck:()=>Promise<void>,body:(offer:Readonly<{endpoint:string;secret:string}>,acknowledged:Promise<void>)=>Promise<T>):Promise<T>{
 if(validateJsonSchemaSubset(schema.definitions.Identity,original).length||validateJsonSchemaSubset(schema.definitions.Identity,expected).length||expected.sourceDigest!==original.sourceDigest||expected.pid===original.pid||expected.owner===original.owner||expected.port===original.port||typeof recheck!=="function"||typeof body!=="function")throw Error("Distinct exact-cut successor identity required");
 const secret=randomBytes(32).toString("hex");let accept!:()=>void,reject!:(error:unknown)=>void,used=false;
 const acknowledged=new Promise<void>((yes,no)=>{accept=yes;reject=no;});void acknowledged.catch(()=>{});
 const server=createServer({maxHeaderSize:4096},async(request,response)=>{
  const supplied=request.headers["x-semio-successor"];
  if(used||request.method!=="POST"||request.url!=="/ready"||typeof supplied!=="string"||!/^[a-f0-9]{64}$/.test(supplied)||!timingSafeEqual(Buffer.from(supplied),Buffer.from(secret))){request.resume();response.writeHead(403);response.end();return;}
  let size=0;const chunks:Buffer[]=[];try{for await(const part of request){const chunk=Buffer.from(part);size+=chunk.length;if(size>1024)throw Error("Bounded successor acknowledgment required");chunks.push(chunk);}const value:unknown=JSON.parse(Buffer.concat(chunks).toString("utf8"));if(validateJsonSchemaSubset(schema.definitions.Identity,value).length||!["pid","sourceDigest","owner","port"].every(key=>(value as Record<string,unknown>)[key]===expected[key as keyof typeof expected]))throw Error("Exact successor acknowledgment required");await recheck();signal.throwIfAborted();if(used)throw Error("Successor already acknowledged");used=true;response.writeHead(204);response.end();accept();}catch{if(!response.headersSent){response.writeHead(400);response.end();}else response.destroy();}
 });
 server.maxConnections=4;server.headersTimeout=5000;server.requestTimeout=5000;server.on("clientError",(_error,socket)=>socket.destroy());
 const abort=()=>reject(signal.reason??Error("Successor acknowledgment cancelled"));signal.addEventListener("abort",abort,{once:true});
 try{signal.throwIfAborted();await new Promise<void>((yes,no)=>{server.once("error",no);server.listen(0,"127.0.0.1",()=>{server.off("error",no);yes();});});const address=server.address();if(!address||typeof address==="string")throw Error("Loopback successor endpoint required");const result=await body(Object.freeze({endpoint:`http://127.0.0.1:${address.port}/ready`,secret}),acknowledged);await acknowledged;return result;}
 finally{signal.removeEventListener("abort",abort);reject(Error("Successor acknowledgment closed"));if(server.listening){const closed=new Promise<void>(yes=>server.close(()=>yes()));server.closeAllConnections();await closed;}}
}

/** ✅️ Sends readiness only after the successor's own custody and listening endpoint are rechecked. */
export async function acknowledgeBrowserSuccessorV1(offer:Readonly<{endpoint:string;secret:string}>,identity:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>,signal:AbortSignal,recheck:()=>Promise<void>):Promise<void>{
 if(validateJsonSchemaSubset(schema.definitions.Identity,identity).length||!/^[a-f0-9]{64}$/.test(offer.secret)||!/^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}\/ready$/.test(offer.endpoint))throw Error("Valid private successor offer required");
 await recheck();signal.throwIfAborted();const response=await fetch(offer.endpoint,{method:"POST",headers:{"x-semio-successor":offer.secret,"content-type":"application/json"},body:JSON.stringify(identity),signal});if(response.status!==204)throw Error("Successor acknowledgment refused");await recheck();
}

