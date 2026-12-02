import {readdirSync,mkdirSync,appendFileSync,writeFileSync} from "node:fs";
import {generateKeyPairSync} from "node:crypto";
import {join} from "node:path";

const pick=(base:string,suffix:string):string=>{const name=readdirSync(base).find(row=>row.endsWith(suffix));if(!name)throw Error(`${base} lacks *${suffix}`);return join(base,name);};
const BASE=process.env.H441_BASE??"/Users/ueli/Documents/semio";
let build=BASE;for(const part of ["framework","products","repo","modules","library","build"])build=pick(build,part);
const mod=(...parts:string[]):Promise<any>=>{let at=build;for(const part of parts)at=pick(at,part);return import(pick(at,".ts"));};
const runtimeBase=(()=>{let at=BASE;for(const part of ["framework","packages","typescript","runtime","serve"])at=pick(at,part);return at;})();

const dir=process.env.H441_DIR!,port=Number(process.env.H441_PORT??7101),sealedPort=Number(process.env.H441_SEALED_PORT??7102);
const profiler=process.env.H441_PROFILER==="1",lagWatch=process.env.H441_LAG!=="0",maintenance=Number(process.env.H441_MAINTENANCE??60),ceilingEnv=process.env.H441_CEILING===undefined?undefined:Number(process.env.H441_CEILING);
const metricsPath=process.env.H441_METRICS!;
mkdirSync(dir,{recursive:true});

const {startRemoteCacheServerV1,createRemoteCacheHandlerV1}=await mod("remote-cache","server");
const {createSealedHandlerV1,exchangePrivateKeyV1,exchangePublicKeyV1}=await mod("remote-cache","sealed");
const {createCasStoreV1}=await mod("cas","store");
const {createStallProfilerV1,createLoopLagWatchV1}=await (async()=>{let at=build;for(const part of ["remote-execution","sidecar","shared"])at=pick(at,part);return import(pick(at,".ts"));})();
const {runtimeServeV1}=await import(pick(runtimeBase,".ts"));

const casRoot=process.env.H441_CAS??join(dir,"cas");
const host=createCasStoreV1({root:casRoot,refuseOverCap:false,evicting:()=>{}});
const lines:string[]=[];
const server=await startRemoteCacheServerV1({report:line=>{appendFileSync(join(dir,"report.log"),line+"\n");},host:"127.0.0.1",port,directory:process.env.H441_INDEX??join(dir,"index"),maximumBytes:2**31,maximumEntryBytes:2**30,maximumAgeDays:30,defaultInstance:"main",tokens:{},validation:"off",maintenanceSeconds:maintenance,startupScan:"background",hostStore:host,sliceMilliseconds:10,...ceilingEnv===undefined?{}:{maximumConcurrentRequests:ceilingEnv},retention:{minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:Number(process.env.H441_CONSISTENCY??4096),dropLogBytes:67108864}});

const seed=generateKeyPairSync("ed25519"),privateRaw=(seed.privateKey.export({type:"pkcs8",format:"der"}) as Buffer).toString("base64url"),publicRaw=(seed.publicKey.export({type:"spki",format:"der"}) as Buffer).toString("base64url");
const exchangeKey=exchangePrivateKeyV1(privateRaw);
let handlerRef:any;const handler=createRemoteCacheHandlerV1({store:server.store,claims:server.claims,tokens:{},defaultInstance:"main",validation:"off",hostStore:host});
const memoryMod=process.env.H441_GOVERNOR==="1"?await mod("remote-cache","memory"):undefined;
const buffers=memoryMod===undefined?undefined:memoryMod.createRemoteCacheBufferBudgetV1({bytes:process.env.H441_SOFT_MB===undefined?memoryMod.remoteCacheMemoryBoundsV1(Number(process.env.H441_HOST_GIB??32)*2**30).bufferBytes:Number(process.env.H441_BUFFER_MB??64)*2**20,level:()=>governor?.level()??0});
const sealed=createSealedHandlerV1({privateKey:exchangeKey,group:"h441",maximumBytes:2**30,handle:handler,...buffers===undefined?{}:{budget:buffers,busy:()=>"Busy / Ausgelastet"}});
let governor:{level():number;bounds:{softBytes:number;hardBytes:number}}|undefined,levels:number[]=[0,0,0];
if(process.env.H441_GOVERNOR==="1"){
 const memory=await mod("remote-cache","memory"),{dropCasTransientsCacheV1}=await (async()=>{let at=build;for(const part of ["cas","pins"])at=pick(at,part);return import(pick(at,".ts"));})();
 governor=await memory.startRemoteCacheMemoryGovernorV1({hostBytes:Number(process.env.H441_HOST_GIB??32)*2**30,...process.env.H441_SOFT_MB===undefined?{}:{bounds:{softBytes:Number(process.env.H441_SOFT_MB)*2**20,hardBytes:Number(process.env.H441_HARD_MB)*2**20,bufferBytes:Number(process.env.H441_BUFFER_MB??64)*2**20}},sampleMilliseconds:Number(process.env.H441_SAMPLE_GOV??250),shed:()=>{server.store.shed();dropCasTransientsCacheV1(casRoot);},report:(record:any)=>appendFileSync(join(dir,"governor.log"),JSON.stringify(record)+"\n")});
}
const ceiling=ceilingEnv??256;let active=0,refused=0;
await runtimeServeV1({hostname:"127.0.0.1",port:sealedPort,idleTimeoutSeconds:60,maximumRequestBodyBytes:2**31,fetch:async(request:Request,peer?:string)=>{
 if(active>=ceiling){refused++;return new Response("Busy\n",{status:503,headers:{"retry-after":"1"}});}
 active++;try{return (await sealed(request,peer))??handler(request,peer);}finally{active--;}
}});
writeFileSync(join(dir,"public.txt"),publicRaw);

if(profiler||lagWatch){
 const profile=profiler?await createStallProfilerV1():undefined;
 const lag=createLoopLagWatchV1({intervalMilliseconds:1000,thresholdMilliseconds:1500,attributeMilliseconds:400,...profile===undefined?{}:{profile},report:(line:string)=>appendFileSync(join(dir,"lag.log"),line+"\n")});
 setInterval(()=>lag.tick(),1000).unref();
}
const jsc=await import("bun:jsc") as {heapStats():Record<string,number>};
setInterval(()=>{
 const usage=process.memoryUsage(),stats=jsc.heapStats();
 appendFileSync(metricsPath,JSON.stringify({t:Date.now(),rss:usage.rss,heapUsed:usage.heapUsed,external:usage.external,arrayBuffers:usage.arrayBuffers,heapSize:stats.heapSize,heapCapacity:stats.heapCapacity,extra:stats.extraMemorySize,objects:stats.objectCount,level:governor?.level()??0,protectedObjects:stats.protectedObjectCount,active,refused,store:server.store.usage().entries})+"\n");
},Number(process.env.H441_SAMPLE_MS??15000)).unref();
Bun.serve({hostname:"127.0.0.1",port:port+20,fetch:async(request:Request)=>{
 const url=new URL(request.url);
 if(url.pathname==="/gc"){Bun.gc(true);return new Response("gc\n");}
 if(url.pathname==="/snap"){
  if(url.searchParams.get("gc")==="1")Bun.gc(true);
  const text=Bun.generateHeapSnapshot("v8") as unknown as string|object;const snapshot=typeof text==="string"?JSON.parse(text):text as any;
  const fields:string[]=snapshot.snapshot.meta.node_fields,stride=fields.length,nodes:number[]=snapshot.nodes,strings:string[]=snapshot.strings,types:string[]=snapshot.snapshot.meta.node_types[0];
  const typeAt=fields.indexOf("type"),nameAt=fields.indexOf("name"),sizeAt=fields.indexOf("self_size");
  const sums=new Map<string,{size:number;count:number}>();let total=0;
  for(let at=0;at<nodes.length;at+=stride){const key=`${types[nodes[at+typeAt]!]}:${strings[nodes[at+nameAt]!]!.slice(0,60)}`,row=sums.get(key)??{size:0,count:0};row.size+=nodes[at+sizeAt]!;row.count++;total+=nodes[at+sizeAt]!;sums.set(key,row);}
  const top=[...sums].sort((a,b)=>b[1].size-a[1].size).slice(0,40).map(([key,row])=>`${(row.size/1048576).toFixed(1)} MB ${row.count}x ${key}`);
  const edgeFields:string[]=snapshot.snapshot.meta.edge_fields,edgeStride=edgeFields.length,edges:number[]=snapshot.edges,countAt=fields.indexOf("edge_count"),nameEdgeAt=edgeFields.indexOf("name_or_index"),toAt=edgeFields.indexOf("to_node"),typeEdgeAt=edgeFields.indexOf("type"),edgeTypes:string[]=snapshot.snapshot.meta.edge_types[0];
  const big:{size:number;at:number}[]=[];for(let at=0;at<nodes.length;at+=stride){const size=nodes[at+sizeAt]!;if(size>2*1048576)big.push({size,at});}
  big.sort((a,b)=>b.size-a.size);
  const owners=new Map<number,string[]>();let edgeAt=0;for(let at=0;at<nodes.length;at+=stride){const count=nodes[at+countAt]!;for(let index=0;index<count;index++){const to=edges[edgeAt+toAt]!;if(big.some(row=>row.at===to)){const label=edgeTypes[edges[edgeAt+typeEdgeAt]!]==="property"||edgeTypes[edges[edgeAt+typeEdgeAt]!]==="internal"?String(strings[edges[edgeAt+nameEdgeAt]!]).slice(0,40):String(edges[edgeAt+nameEdgeAt]);const list=owners.get(to)??[];if(list.length<3)list.push(`${types[nodes[at+typeAt]!]}:${strings[nodes[at+nameAt]!]!.slice(0,40)}.${label}`);owners.set(to,list);}edgeAt+=edgeStride;}}
  const bigLines=big.slice(0,12).map(row=>`${(row.size/1048576).toFixed(1)} MB ${strings[nodes[row.at+nameAt]!]!.slice(0,40)} <- ${(owners.get(row.at)??[]).join(" | ")}`);
  return new Response(`total ${(total/1048576).toFixed(1)} MB nodes ${nodes.length/stride}\n${top.join("\n")}\nBIG NODES\n${bigLines.join("\n")}\n`);
 }
 return new Response("no\n",{status:404});
}});
process.stdout.write(`ready ${port} ${sealedPort}\n`);
await new Promise(()=>{});
