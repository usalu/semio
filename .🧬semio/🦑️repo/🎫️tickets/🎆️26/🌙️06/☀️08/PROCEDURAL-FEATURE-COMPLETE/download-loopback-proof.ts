import assert from "node:assert/strict";
import {createServer} from "node:http";
import {resolve} from "node:path";
const {downloadFiles} = await import(resolve(process.argv[2]!));
const original="abcDEFG", replacement="xyzWXYZ", first='"first"', next='"second"';
for(const row of [{initial:first,resumed:first,wanted:original,range:true},{initial:'W/"first"',resumed:next,wanted:replacement,range:false},{initial:first,resumed:next,wanted:undefined,range:true}]) {
 const prefix=Promise.withResolvers<void>(), requests:Array<{range?:string;tag?:string}>=[], stored=new Map([["cached","kept"]]), progress:number[]=[];
 const server=createServer((request,response)=>{
  requests.push({range:request.headers.range,tag:request.headers["if-range"] as string|undefined});
  if(requests.length===1){response.writeHead(200,{ETag:row.initial});response.write("abc");void prefix.promise.then(()=>response.destroy());return;}
  const bytes=row.resumed===first?original:replacement;
  if(row.range){response.writeHead(206,{ETag:row.resumed,"Content-Range":"bytes 3-6/7"});response.end(bytes.slice(3));}
  else {response.writeHead(200,{ETag:row.resumed});response.end(bytes);}
 });
 await new Promise<void>((ready,reject)=>server.once("error",reject).listen(0,"127.0.0.1",ready));
 const address=server.address();assert(address&&typeof address!=="string");
 const url="http://127.0.0.1:"+address.port+"/component";
 try {
  const operation=downloadFiles([{url:"cached",bytes:4},{url,bytes:7}],{fetch:(file:string,options:RequestInit)=>fetch(file,options),cache:{match:async(file:string)=>stored.get(file),put:async(file:string,response:Response)=>{stored.set(file,await response.text());}}},({received}:{received:number})=>{progress.push(received);if(received>=7)prefix.resolve();},AbortSignal.timeout(6000),{concurrency:1,idleTimeoutMs:2000,pause:async()=>{}});
  if(row.wanted!==undefined)assert.equal(await operation,"stored");
  else await assert.rejects(operation,/representation changed/u);
  assert.deepEqual(requests,[{range:undefined,tag:undefined},row.range?{range:"bytes=3-",tag:first}:{range:undefined,tag:undefined}]);
  assert.equal(stored.get(url),row.wanted);assert.equal(stored.get("cached"),"kept");
  assert(progress.every((value,index)=>index===0||value>=progress[index-1]!));
  assert.equal(progress.at(-1),row.wanted===undefined?7:11);
  console.log(JSON.stringify({initial:row.initial,reopened:requests[1],verified:row.wanted??"refused",progress}));
 } finally {prefix.resolve();server.closeAllConnections();await new Promise<void>(closed=>server.close(()=>closed()));}
}
