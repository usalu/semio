/** 🖥️ A minimal Bazel HTTP cache for `measure-drain.ts` (independent of the repo's server, so peers editing it never skew a measurement): `PUT /<instance>/cas/<sha256>` hashes the streamed body and answers 400 on a digest mismatch, `PUT /<instance>/ac/<key>` keeps the key, `HEAD` answers from the kept keys; prints its URL and serves until it is killed. */
import {createHash} from "node:crypto";
const kept=new Set<string>();
const server=Bun.serve({port:0,hostname:"127.0.0.1",maxRequestBodySize:2**33,async fetch(request){
 const [,instance,kind,key]=new URL(request.url).pathname.split("/");
 if(instance===undefined||(kind!=="cas"&&kind!=="ac")||key===undefined)return new Response("",{status:404});
 if(request.method==="HEAD")return new Response(null,{status:kept.has(kind+key)?200:404});
 if(request.method!=="PUT")return new Response("",{status:405});
 const hash=createHash("sha256");let size=0;
 for await(const chunk of request.body!){hash.update(chunk);size+=chunk.length;}
 if(kind==="cas"&&hash.digest("hex")!==key)return new Response("Digest mismatch",{status:400});
 kept.add(kind+key);return new Response(String(size),{status:200});
}});
console.log(`http://127.0.0.1:${server.port}`);
