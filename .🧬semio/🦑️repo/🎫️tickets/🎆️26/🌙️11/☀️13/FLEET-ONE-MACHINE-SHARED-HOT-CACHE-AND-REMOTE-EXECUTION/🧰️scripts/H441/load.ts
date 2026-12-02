import {readdirSync,readFileSync,appendFileSync} from "node:fs";
import {createHash,randomFillSync} from "node:crypto";
import {join} from "node:path";
const pick=(base:string,suffix:string):string=>{const name=readdirSync(base).find(row=>row.endsWith(suffix));if(!name)throw Error(`${base} lacks *${suffix}`);return join(base,name);};
const BASE=process.env.H441_BASE??"/Users/ueli/Documents/semio";
let at=BASE;for(const part of ["framework","products","repo","modules","library","build","remote-cache","sealed"])at=pick(at,part);
const {createSealedFetchV1}=await import(pick(at,".ts"));
const dir=process.env.H441_DIR!,sealedPort=Number(process.env.H441_SEALED_PORT??7102),rate=Number(process.env.H441_RATE??100),workers=Number(process.env.H441_WORKERS??64),seconds=Number(process.env.H441_SECONDS??300);
const burstEvery=Number(process.env.H441_BURST_EVERY??0),burstWorkers=Number(process.env.H441_BURST_WORKERS??600),bigPuts=process.env.H441_BIG!=="0",log=process.env.H441_LOAD_LOG!;
const mix=(process.env.H441_MIX??"cas-get:55,cas-put:15,ac-get:10,ac-miss:8,ac-put:5,cas-has:5,status:2").split(",").map(row=>row.split(":")as[string,string]).map(([name,weight])=>[name,Number(weight)]as const);
const pub=readFileSync(join(dir,"public.txt"),"utf8"),sealedFetch=createSealedFetchV1({group:"h441",serverKey:()=>pub}) as typeof fetch;
const url=(path:string)=>`http://127.0.0.1:${sealedPort}${path}`;
const pool=Buffer.alloc(128*1024*1024);randomFillSync(pool);
let counter=0;
const size=():number=>{const u=Math.random(),n=Math.sqrt(-2*Math.log(Math.max(u,1e-12)))*Math.cos(2*Math.PI*Math.random());let bytes=Math.floor(49152*Math.exp(1.9*n));if(bigPuts&&Math.random()<0.0007)bytes=8*1048576+Math.floor(Math.random()*56*1048576);return Math.max(64,Math.min(bytes,64*1048576));};
const blob=(bytes:number):Buffer=>{const start=Math.floor(Math.random()*(pool.length-bytes>0?pool.length-bytes:1));const out=Buffer.from(pool.subarray(start,start+Math.min(bytes,pool.length)));out.writeUInt32BE(++counter>>>0,0);out.writeUInt32BE((Math.random()*2**32)>>>0,4);return out;};
const keys:string[]=[],acs:string[]=[];
if(process.env.H441_AC_LIST){for(const line of readFileSync(process.env.H441_AC_LIST,"utf8").split("\n"))if(/^[0-9a-f]{64}$/.test(line))acs.push(line);}
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const total=mix.reduce((sum,[,weight])=>sum+weight,0);
const stats:Record<string,number>={};const bump=(key:string)=>{stats[key]=(stats[key]??0)+1;};
const choose=():string=>{let roll=Math.random()*total;for(const [name,weight] of mix){roll-=weight;if(roll<0)return name;}return mix[0]![0];};
const once=async():Promise<void>=>{
 const kind=choose();
 try{
  let response:Response;
  if(kind==="cas-put"||(kind==="cas-get"&&keys.length<50)){const body=blob(size()),key=hash(body);stats.bytesOut=(stats.bytesOut??0)+body.length;response=await sealedFetch(url(`/main/cas/${key}`),{method:"PUT",body});if(response.status<300&&keys.length<30000)keys.push(key);else if(response.status<300)keys[Math.floor(Math.random()*keys.length)]=key;}
  else if(kind==="cas-get"){response=await sealedFetch(url(`/main/cas/${keys[Math.floor(Math.random()*keys.length)]}`));}
  else if(kind==="cas-has"){response=await sealedFetch(url(`/main/cas/${keys[Math.floor(Math.random()*keys.length)]}`),{method:"HEAD"});}
  else if(kind==="ac-put"){const key=hash(blob(32));response=await sealedFetch(url(`/${process.env.H441_NS??"main"}/ac/${key}`),{method:"PUT",body:blob(2000+Math.floor(Math.random()*30000))});if(response.status<300&&acs.length<30000)acs.push(key);else if(response.status<300)acs[Math.floor(Math.random()*acs.length)]=key;}
  else if(kind==="ac-get"&&acs.length>0){response=await sealedFetch(url(`/${process.env.H441_NS??"main"}/ac/${acs[Math.floor(Math.random()*acs.length)]}`));}
  else if(kind==="ac-miss"||kind==="ac-get"){response=await sealedFetch(url(`/${process.env.H441_NS??"main"}/ac/${hash(blob(32))}`));}
  else response=await sealedFetch(url(`/status`));
  const got=(await response.arrayBuffer()).byteLength;stats.bytesIn=(stats.bytesIn??0)+got;bump(`${kind}:${response.status}`);
 }catch(error){bump(`${kind}:err`);}
};
const began=Date.now();let inflight=0,burst=0;
const tick=setInterval(()=>{
 const spawn=Math.max(0,Math.round(rate/10));
 for(let index=0;index<spawn;index++){if(inflight>=workers+burst)break;inflight++;void once().finally(()=>{inflight--;});}
},100);
let bursting=false;
if(burstEvery>0)setInterval(()=>{bursting=true;burst=burstWorkers;const end=Date.now()+5000;const fire=setInterval(()=>{if(Date.now()>end){clearInterval(fire);burst=0;bursting=false;return;}for(let index=0;index<burstWorkers/10;index++){if(inflight>=workers+burst)break;inflight++;void once().finally(()=>{inflight--;});}},100);},burstEvery*1000);
const report=setInterval(()=>{appendFileSync(log,JSON.stringify({t:Date.now(),inflight,bursting,stats})+"\n");},30000);
await new Promise(done=>setTimeout(done,seconds*1000));
clearInterval(tick);clearInterval(report);appendFileSync(log,JSON.stringify({t:Date.now(),final:true,stats})+"\n");process.exit(0);
