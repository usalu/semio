import {readdir,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFleetPowerV1} from "./🔌️power/🟨️.mjs";
import {readFleetResourcesV1} from "./🌡️resources/🟨️.mjs";
import {readFleetStorageV1} from "./💽️storage/🟨️.mjs";

const ORIGIN=/^[a-z0-9][a-z0-9-]{0,39}$/u;
const time=value=>Number.isSafeInteger(value)&&value>0?value:null;
const bytes=value=>Number.isSafeInteger(value)&&value>=0?value:null;
const json=async file=>{try{return JSON.parse(await readFile(file,"utf8"));}catch{return undefined;}};
const settle=async(promise,budgetMs)=>{let timer;try{return await Promise.race([promise.then(value=>({value}),()=>({failed:true})),new Promise(done=>{timer=setTimeout(()=>done({late:true}),budgetMs);})]);}finally{clearTimeout(timer);}};

/** 🧾️ The roster and readiness facts of every origin of the store: platform from the mesh roster, host name from `ready.json`. */
async function originFactsV1(storeRoot){
 const facts=new Map(),fact=id=>{if(!facts.has(id))facts.set(id,{platform:null,host:null});return facts.get(id);};
 const roster=join(storeRoot,"v1","fleet","mesh","roster"),origins=join(storeRoot,"v1","origins");
 const [entries,folders]=await Promise.all([readdir(roster).catch(()=>[]),readdir(origins,{withFileTypes:true}).catch(()=>[])]);
 await Promise.all([
  ...entries.filter(name=>name.endsWith(".json")&&ORIGIN.test(name.slice(0,-5))).map(async name=>{const row=await json(join(roster,name));if(row?.originId===name.slice(0,-5))fact(row.originId).platform=typeof row.platform==="string"?row.platform:null;}),
  ...folders.filter(entry=>entry.isDirectory()&&ORIGIN.test(entry.name)).map(async entry=>{const ready=await json(join(origins,entry.name,"ready.json"));const row=fact(entry.name);if(typeof ready?.host==="string")row.host=ready.host.replace(/\.fritz\.box$|\.local$/u,"");if(row.platform===null&&typeof ready?.platform==="string")row.platform=ready.platform;})
 ]);
 return facts;
}

/** 🖥️ One row per fleet machine (schema `🧬️machines.json`): its Shelly outlet and power draw, CPU, memory, disk and repo storage, each with its observation time, joined from the store by origin. Every reader has `budgetMs`; a late or failed one leaves its column empty and marks the answer `partial`. */
export async function readMachinesV1({storeRoot,observer=null,nowMs=Date.now(),staleMs=60000,budgetMs=5000,readers={power:readFleetPowerV1,resources:readFleetResourcesV1,storage:readFleetStorageV1}}){
 const [facts,power,resources,storage]=await Promise.all([settle(originFactsV1(storeRoot),budgetMs),settle(Promise.resolve().then(()=>readers.power({storeRoot,nowMs,staleMs})),budgetMs),settle(Promise.resolve().then(()=>readers.resources({storeRoot,nowMs,staleMs,budgetMs})),budgetMs),settle(Promise.resolve().then(()=>readers.storage({storeRoot,nowMs})),budgetMs)]);
 const known=facts.value??new Map(),plugs=power.value?.machines??{},hosts=resources.value?.machines??{},disks=storage.value?.machines??{};
 const ids=[...new Set([...known.keys(),...Object.keys(plugs),...Object.keys(hosts),...Object.keys(disks)])].filter(id=>ORIGIN.test(id)).sort((left,right)=>left.localeCompare(right,"en"));
 const machines=ids.map(origin=>{
  const fact=known.get(origin)??{platform:null,host:null},plug=plugs[origin],host=hosts[origin],disk=disks[origin];
  return {origin,platform:fact.platform,host:fact.host,fresh:host?.fresh===true,
   power:plug===undefined?null:{device:plug.device,channel:plug.channel,label:plug.label??null,on:typeof plug.on==="boolean"?plug.on:null,watts:typeof plug.watts==="number"&&plug.watts>=0?plug.watts:null,atMs:time(plug.atMs),source:plug.source==="calibration"?"calibration":"binding"},
   cpu:host?.cpu===undefined?null:{busy:typeof host.cpu.busy==="number"?Math.min(1,Math.max(0,host.cpu.busy)):null,load:typeof host.cpu.load==="number"&&host.cpu.load>=0?host.cpu.load:null,cores:Number.isSafeInteger(host.cpu.cores)&&host.cpu.cores>0?host.cpu.cores:null,atMs:time(host.atMs)},
   memory:host?.memory===undefined?null:{totalBytes:bytes(host.memory.totalBytes),usedBytes:bytes(host.memory.usedBytes),pressure:typeof host.memory.pressure==="string"||typeof host.memory.pressure==="number"?host.memory.pressure:null,atMs:time(host.atMs)},
   disk:(measured=>measured===undefined?null:{freeBytes:bytes(measured.disk.freeBytes),totalBytes:bytes(measured.disk.totalBytes),atMs:time(measured.atMs)})([host,disk].find(row=>bytes(row?.disk?.freeBytes)!==null)??(host?.disk===undefined?undefined:host)),
   storage:disk?.storage===undefined?null:{totalBytes:bytes(disk.storage.totalBytes),cacheBytes:bytes(disk.storage.cacheBytes),atMs:time(disk.atMs)}};
 });
 const outlets=(power.value?.outlets??[]).map(row=>({device:row.device,channel:row.channel,label:row.label??null,on:typeof row.on==="boolean"?row.on:null,watts:typeof row.watts==="number"&&row.watts>=0?row.watts:null,atMs:time(row.atMs),origin:typeof row.origin==="string"?row.origin:null}));
 return {version:1,observedAtMs:nowMs,observer,partial:[facts,power,resources,storage].some(result=>result.value===undefined)||resources.value?.partial===true,machines,outlets};
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [storeRoot]=process.argv.slice(2);
 if(storeRoot===undefined){process.exitCode=2;}
 else process.stdout.write(`${JSON.stringify(await readMachinesV1({storeRoot:resolve(storeRoot)}))}\n`,()=>process.exit(0));
}
