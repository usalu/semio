/** 🔬️ Sends each kind of request to an isolated cache server in a child process, forces a full collection there and counts which objects stay.
 * Usage: bun leak-probe.ts <tree root> [requests per kind] */
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {connect} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createInterface} from "node:readline";
import {Readable} from "node:stream";
const [root,role]=[process.argv[2]!,process.argv[3]??"500"],library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
if(role==="serve"){
 const {startRemoteCacheServerV1}=await import(join(library,"🌐️remote-cache/🖥️server/🟦️.ts")),{createCasStoreV1}=await import(join(library,"🗄️cas/🗃️store/🟦️.ts")),{heapStats}=await import("bun:jsc"),directory=process.argv[4]!;
 const server=await startRemoteCacheServerV1({directory:join(directory,"cache"),host:"127.0.0.1",port:0,maximumBytes:2**28,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{},hostStore:createCasStoreV1({root:join(directory,"cas")}),report:()=>{}});
 console.log(server.url);
 for await(const line of createInterface({input:process.stdin})){
  if(line!=="count")continue;
  await Bun.sleep(1500);Bun.gc(true);await Bun.sleep(100);Bun.gc(true);
  const stats=heapStats(),kinds=stats.objectTypeCounts as Record<string,number>;
  console.log(JSON.stringify({heap:Math.round(stats.heapSize/1024),objects:stats.objectCount,generators:kinds.AsyncFunctionGenerator??0,exceptions:kinds.Exception??0,promises:kinds.Promise??0,strings:kinds.string??0,requests:kinds.Request??0,signals:kinds.AbortSignal??0,rss:process.memoryUsage.rss()>>20}));
 }
 await server.stop();process.exit(0);
}
const folder=mkdtempSync(join(tmpdir(),"leak-probe-")),child=Bun.spawn([process.execPath,import.meta.path,root,"serve",folder],{stdin:"pipe",stdout:"pipe",stderr:"inherit"}),lines=createInterface({input:Readable.fromWeb(child.stdout as never)})[Symbol.asyncIterator](),next=async()=>String((await lines.next()).value);
const url=await next(),port=Number(new URL(url).port),count=Number(role),sha=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex"),blob=(index:number,size=512)=>{const bytes=new Uint8Array(size).fill(index%251);new DataView(bytes.buffer).setUint32(0,index);return bytes;};
const measure=async()=>{child.stdin.write("count\n");child.stdin.flush();return JSON.parse(await next()) as Record<string,number>;};
const each=async(run:(index:number)=>Promise<unknown>)=>{let at=0;await Promise.all(Array.from({length:32},async()=>{for(;;){const index=at++;if(index>=count)return;await run(index).catch(()=>undefined);}}));};
const drained=async(answer:Promise<Response>)=>{const response=await answer;await response.arrayBuffer();return response.status;};
const raw=(text:string,body:Uint8Array|undefined,closeAfterMs:number)=>new Promise<void>(done=>{const socket=connect(port,"127.0.0.1",()=>{socket.write(text);if(body)socket.write(body);setTimeout(()=>{socket.destroy();done();},closeAfterMs);});socket.on("error",()=>done());socket.resume();});
const known=blob(1),large=blob(7,2**22),lease={"x-semio-lease":"input:probe"};
const leaseHeader=(await import(join(library,"🗄️cas/📌️pins/🟦️.ts"))).CAS_LEASE_HEADER_V1 as string;delete (lease as Record<string,string>)["x-semio-lease"];(lease as Record<string,string>)[leaseHeader]="input:probe";
for(const bytes of [known,large])await drained(fetch(`${url}/cas/${sha(bytes)}`,{method:"PUT",body:bytes as BodyInit}));
const missing=(index:number)=>sha(new TextEncoder().encode("absent"+index));
const kinds:Record<string,(index:number)=>Promise<unknown>>={
 "healthz":()=>drained(fetch(url+"/healthz")),
 "HEAD hit":()=>drained(fetch(`${url}/cas/${sha(known)}`,{method:"HEAD"})),
 "HEAD miss":index=>drained(fetch(`${url}/cas/${missing(index)}`,{method:"HEAD"})),
 "HEAD hit leased":()=>drained(fetch(`${url}/cas/${sha(known)}`,{method:"HEAD",headers:lease})),
 "PUT blob":index=>{const bytes=blob(index+1000);return drained(fetch(`${url}/cas/${sha(bytes)}`,{method:"PUT",body:bytes as BodyInit}));},
 "PUT leased":index=>{const bytes=blob(index+900000);return drained(fetch(`${url}/cas/${sha(bytes)}`,{method:"PUT",body:bytes as BodyInit,headers:lease}));},
 "GET 4 MiB, client leaves":()=>raw(`GET /cas/${sha(large)} HTTP/1.1\r\nHost: x\r\n\r\n`,undefined,8),
 "HEAD, client leaves at once":index=>raw(`HEAD /cas/${missing(index)} HTTP/1.1\r\nHost: x\r\n\r\n`,undefined,0),
 "PUT, half the body, client leaves":index=>{const bytes=blob(index+5000000,65536);return raw(`PUT /cas/${sha(bytes)} HTTP/1.1\r\nHost: x\r\nContent-Length: ${bytes.length}\r\n\r\n`,bytes.subarray(0,30000),8);},
 "PUT leased, whole body, client leaves":index=>{const bytes=blob(index+7000000,4096);return raw(`PUT /cas/${sha(bytes)} HTTP/1.1\r\nHost: x\r\n${leaseHeader}: input:probe\r\nContent-Length: ${bytes.length}\r\n\r\n`,bytes,0);},
};
let before=await measure();console.log(`start ${JSON.stringify(before)}`);
for(const [name,run] of Object.entries(kinds)){const began=performance.now();await each(run);const after=await measure(),delta=Object.fromEntries(Object.entries(after).map(([key,value])=>[key,value-before[key]!]));console.log(`${name.padEnd(38)} x${count} ${Math.round(performance.now()-began)} ms ${JSON.stringify(delta)}`);before=after;}
child.stdin.end();await child.exited;rmSync(folder,{recursive:true,force:true});
