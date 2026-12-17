import {open,readdir,readFile} from "node:fs/promises";
import {cpus,freemem,loadavg,totalmem} from "node:os";
import {join} from "node:path";

const PEER=/^[a-z0-9][a-z0-9-]{0,39}$/u,MEGABYTE=1048576,MAGIC="SMRG",HEADER_BYTES=64,SLOT_HEADER_BYTES=8,SERIES_BYTES=36,MAXIMUM_NAMES_BYTES=1048576,MAXIMUM_MEMORY_FILE_BYTES=4*MEGABYTE;
const SERIES={busy:"host.cpu.busy",load:"host.cpu.load",cores:"host.cpu.cores",total:"host.memory.total",available:"host.memory.available",compressed:"host.memory.compressed",pressure:"host.memory.pressure",swap:"host.swap.used",free:"host.disk.free",size:"host.disk.total"};
const WANTED=Object.values(SERIES);

/** ⏱️ The rules of the reader: staleness, the deadline budget of one observation, the parallel origins, and per ring tier the newest slots that are searched for the newest sample of a series (the disk series are sampled less often than the others, so the 10 second tier completes what the 1 second tier misses). */
export const fleetResourcesPolicyV1=Object.freeze({staleMs:60000,deadlineMs:3000,concurrency:16,tiers:Object.freeze([Object.freeze({file:"t0.ring",slots:90}),Object.freeze({file:"t1.ring",slots:30})])});

const finite=value=>typeof value==="number"&&Number.isFinite(value)?value:null;
const bytes=value=>finite(value)!==null&&value>=0?Math.round(value):null;
const megabytes=value=>finite(value)!==null&&value>=0?Math.round(value*MEGABYTE):null;
const time=value=>Number.isSafeInteger(value)&&value>0&&value<=253402300799999?value:null;

/** 🧾️ Decodes the 64 byte header of a metric ring (`SMRG`: u32 version in the low and tier in the high half, u32 step ms, u32 slots, u32 series, u32 names bytes, u32 slot bytes, u32 data offset (the names end rounded up to 8), u64 check, u64 newest slot ms, u64 created ms; the newline separated series names follow). `null` when the bytes are not a ring. */
export function decodeRingHeaderV1(buffer){
 if(buffer.length<HEADER_BYTES||buffer.toString("latin1",0,4)!==MAGIC)return null;
 const word=buffer.readUInt32LE(4),header={version:word&65535,tier:word>>>16,stepMs:buffer.readUInt32LE(8),slots:buffer.readUInt32LE(12),series:buffer.readUInt32LE(16),namesBytes:buffer.readUInt32LE(20),slotBytes:buffer.readUInt32LE(24),dataOffset:buffer.readUInt32LE(28),newestMs:Number(buffer.readBigUInt64LE(40)),createdMs:Number(buffer.readBigUInt64LE(48))};
 return header.version===1&&header.stepMs>0&&header.slots>0&&header.series>0&&header.namesBytes<=MAXIMUM_NAMES_BYTES&&header.dataOffset>=HEADER_BYTES+header.namesBytes&&header.dataOffset-HEADER_BYTES-header.namesBytes<8&&header.slotBytes>=SLOT_HEADER_BYTES+header.series*SERIES_BYTES?header:null;
}

/** 🔬️ Decodes one ring slot: the u64 slot ms (0 for a never written slot) and per series the u32 sample count with the min, max, sum and last value as f64; `names` selects the series by name, a series without samples is left out. */
export function decodeRingSlotV1(buffer,header,names,wanted){
 const atMs=Number(buffer.readBigUInt64LE(0)),values=new Map();
 if(atMs===0)return {atMs:null,values};
 for(const name of wanted){
  const index=names.indexOf(name),at=SLOT_HEADER_BYTES+index*SERIES_BYTES;
  if(index<0||at+SERIES_BYTES>buffer.length)continue;
  const count=buffer.readUInt32LE(at);
  if(count>0)values.set(name,{count,min:buffer.readDoubleLE(at+4),max:buffer.readDoubleLE(at+12),sum:buffer.readDoubleLE(at+20),last:buffer.readDoubleLE(at+28)});
 }
 return {atMs:time(atMs),values};
}

/** 📈️ The newest sample of every wanted series of one ring file, found among its newest `slots` slots (the slot of the time `ms` is `(ms / step) % slots`); a missing, short or corrupt ring answers an empty map, never throws. */
export async function readRingTailV1(file,wanted=WANTED,slots=fleetResourcesPolicyV1.tiers[0].slots){
 const found=new Map();
 let handle;
 try{
  handle=await open(file,"r");
  const top=Buffer.alloc(HEADER_BYTES);
  if((await handle.read(top,0,HEADER_BYTES,0)).bytesRead<HEADER_BYTES)return found;
  const header=decodeRingHeaderV1(top),names=Buffer.alloc(header?.namesBytes??0);
  if(header===null||(await handle.read(names,0,names.length,HEADER_BYTES)).bytesRead<names.length)return found;
  const list=names.toString("utf8").split("\n"),newest=time(header.newestMs);
  if(newest===null)return found;
  const count=Math.min(slots,header.slots),start=(((Math.floor(newest/header.stepMs)-count+1)%header.slots)+header.slots)%header.slots;
  const parts=start+count<=header.slots?[[start,count]]:[[start,header.slots-start],[0,count-(header.slots-start)]];
  const rows=[];
  for(const [from,length] of parts){
   const block=Buffer.alloc(length*header.slotBytes),{bytesRead}=await handle.read(block,0,block.length,header.dataOffset+from*header.slotBytes);
   for(let row=0;(row+1)*header.slotBytes<=bytesRead;row++)rows.push(decodeRingSlotV1(block.subarray(row*header.slotBytes,(row+1)*header.slotBytes),header,list,wanted));
  }
  for(const row of rows.filter(row=>row.atMs!==null&&row.atMs<=newest+header.stepMs).sort((left,right)=>left.atMs-right.atMs))
   for(const [name,value] of row.values)found.set(name,{...value,atMs:row.atMs});
 }catch{return new Map();}
 finally{await handle?.close().catch(()=>{});}
 return found;
}

async function readRingsV1(directory,policy){
 const found=new Map();
 for(const tier of policy.tiers){
  const missing=WANTED.filter(name=>!found.has(name));
  if(missing.length===0)break;
  for(const [name,value] of await readRingTailV1(join(directory,"metrics",tier.file),missing,tier.slots))found.set(name,value);
 }
 return found;
}

/** 🧠️ Projects the memory record `memory.json` of an origin (`host` totals in megabytes): `undefined` when it is corrupt or names no total. */
export function projectMemoryRecordV1(record){
 const host=record?.host,atMs=time(record?.atMs),total=megabytes(host?.totalMegabytes),available=megabytes(host?.availableMegabytes);
 if(record?.version!==1||atMs===null||total===null||total===0||available===null)return undefined;
 return {atMs,total,available:Math.min(available,total),compressed:megabytes(host.compressedMegabytes),swap:megabytes(host.swapUsedMegabytes),pressure:typeof host.pressure==="string"||finite(host.pressure)!==null?host.pressure:null};
}

async function readMemoryRecord(file){
 let handle;
 try{
  handle=await open(file,"r");
  const buffer=Buffer.alloc(MAXIMUM_MEMORY_FILE_BYTES),{bytesRead}=await handle.read(buffer,0,buffer.length,0);
  try{return {present:true,record:projectMemoryRecordV1(JSON.parse(buffer.toString("utf8",0,bytesRead)))};}catch{return {present:true,record:undefined};}
 }catch{return {present:false,record:undefined};}
 finally{await handle?.close().catch(()=>{});}
}

/** 🧮️ Merges the memory record and the ring samples of one origin into a machine entry of `🧬️resources.json`: memory comes from the record when it is valid and from the ring otherwise, CPU and disk from the ring; a source older than `staleMs` is dropped while another source is fresh, so one stale file never passes as current. */
export function projectMachineV1(memory,ring,nowMs,staleMs=fleetResourcesPolicyV1.staleMs){
 const value=name=>ring.get(name),sampleAt=ring.size===0?null:Math.max(...[...ring.values()].map(sample=>sample.atMs)),recordAt=memory?.atMs??null;
 const ages=[recordAt,sampleAt].filter(at=>at!==null),atMs=ages.length===0?null:Math.max(...ages),isFresh=at=>at!==null&&nowMs-at<=staleMs;
 const keepMemory=memory!==undefined&&(isFresh(recordAt)||!isFresh(sampleAt)),keepRing=isFresh(sampleAt)||!isFresh(recordAt),pick=name=>keepRing?value(name)?.last:undefined;
 const total=keepMemory?memory.total:bytes(pick(SERIES.total)),availableRaw=keepMemory?memory.available:bytes(pick(SERIES.available)),available=total!==null&&availableRaw!==null?Math.min(availableRaw,total):availableRaw;
 const busy=finite(pick(SERIES.busy)),cores=finite(pick(SERIES.cores)),load=finite(pick(SERIES.load)),pressure=finite(pick(SERIES.pressure));
 return {atMs,fresh:isFresh(atMs),
  cpu:{busy:busy===null?null:Math.min(1,Math.max(0,busy/100)),load:load===null||load<0?null:load,cores:cores!==null&&Number.isInteger(cores)&&cores>0?cores:null},
  memory:{totalBytes:total,availableBytes:available,usedBytes:total!==null&&available!==null?total-available:null,compressedBytes:keepMemory?memory.compressed:bytes(pick(SERIES.compressed)),swapUsedBytes:keepMemory?memory.swap:bytes(pick(SERIES.swap)),pressure:keepMemory&&memory.pressure!==null?memory.pressure:pressure},
  disk:{freeBytes:bytes(pick(SERIES.free)),totalBytes:bytes(pick(SERIES.size))}};
}

/** 📊️ The CPU and memory usage of every fleet machine (schema `🧬️resources.json`, fixture `🧪️resources.json`): reads `v1/origins/<origin>/memory.json` and the newest samples of the finest ring tiers under `storeRoot` with bounded concurrency; never throws, an unreadable file gives nulls, and when the deadline budget `deadlineMs` ends the origins read so far are returned with `partial: true`. `signal` cancels like the deadline. */
export async function readFleetResourcesV1({storeRoot,nowMs=Date.now(),staleMs=fleetResourcesPolicyV1.staleMs,deadlineMs=fleetResourcesPolicyV1.deadlineMs,concurrency=fleetResourcesPolicyV1.concurrency,signal,policy=fleetResourcesPolicyV1}){
 const origins=await readdir(join(storeRoot,"v1","origins")).then(names=>names.filter(name=>PEER.test(name)).sort(),()=>[]),done=new Map();
 let next=0,stopped=false,timer;
 const expiry=new Promise(resolve=>{timer=setTimeout(resolve,deadlineMs);if(signal?.aborted)resolve();else signal?.addEventListener("abort",resolve,{once:true});});
 const visit=async origin=>{
  const directory=join(storeRoot,"v1","origins",origin),[memory,ring]=await Promise.all([readMemoryRecord(join(directory,"memory.json")),readRingsV1(directory,policy)]);
  if(memory.present||ring.size>0)done.set(origin,projectMachineV1(memory.record,ring,nowMs,staleMs));else done.set(origin,null);
 };
 const lane=async()=>{while(!stopped&&next<origins.length)await visit(origins[next++]).catch(()=>{});};
 let finished=0;
 const pool=Promise.all(Array.from({length:Math.max(1,Math.min(concurrency,origins.length))},()=>lane())).then(()=>{finished=1;});
 await Promise.race([pool,expiry]);
 stopped=true;clearTimeout(timer);
 const machines={};
 for(const origin of origins){const machine=done.get(origin);if(machine)machines[origin]=machine;}
 return {version:1,observedAtMs:nowMs,partial:finished===0,machines};
}

let hostAvailable;
const hostAvailableReader=()=>hostAvailable??=import("../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts").then(module=>module.hostAvailableBytesV1,()=>undefined);
const delay=(ms,signal)=>new Promise(resolve=>{const timer=setTimeout(resolve,ms);signal?.addEventListener("abort",()=>{clearTimeout(timer);resolve();},{once:true});});
const ticks=()=>cpus().reduce((sum,cpu)=>{const times=Object.values(cpu.times).reduce((all,part)=>all+part,0);return {idle:sum.idle+cpu.times.idle,total:sum.total+times};},{idle:0,total:0});

/** 🌡️ Samples this machine live as one machine entry of `🧬️resources.json`: CPU busy from the `os.cpus()` tick delta over `intervalMs` (cancel with `signal`; the delta so far counts), load and cores from `os`, memory available by the rule of the host-capacity sampler (`hostAvailableBytesV1`: free pages plus the cache and purgeable pages, the notion of Linux `MemAvailable`) when the runtime loads that TypeScript module (bun), else `os.freemem()`, which on macOS counts the free pages alone and under-reads what the machine can still give out.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts */
export async function sampleLocalResourcesV1({intervalMs=500,signal}={}){
 const before=ticks();
 await delay(intervalMs,signal);
 const after=ticks(),span=after.total-before.total,idle=after.idle-before.idle,total=totalmem(),reader=await hostAvailableReader();
 let available;
 try{available=reader?.();}catch{available=undefined;}
 const free=bytes(available)??bytes(freemem())??0,room=Math.min(free,total),atMs=Date.now(),cores=cpus().length;
 return {atMs,fresh:true,
  cpu:{busy:span>0?Math.min(1,Math.max(0,1-idle/span)):null,load:loadavg()[0],cores:cores>0?cores:null},
  memory:{totalBytes:total,availableBytes:room,usedBytes:total-room,compressedBytes:null,swapUsedBytes:null,pressure:null},
  disk:{freeBytes:null,totalBytes:null}};
}
