import {readdir,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFleetPowerV1,readPlugBindingsV1} from "./🔌️power/🟨️.mjs";
import {readFleetResourcesV1} from "./🌡️resources/🟨️.mjs";
import {readFleetStorageV1} from "./💽️storage/🟨️.mjs";
import {readFleetIdentitiesV1} from "./🟨️identity.mjs";
import {duplicateHostNamesV1,machineIssuesV1,readFleetRegistryV1} from "./🟨️consistency.mjs";

const ORIGIN=/^[a-z0-9][a-z0-9-]{0,39}$/u;
const time=value=>Number.isSafeInteger(value)&&value>0?value:null;
const bytes=value=>Number.isSafeInteger(value)&&value>=0?value:null;
const json=async file=>{try{return JSON.parse(await readFile(file,"utf8"));}catch{return undefined;}};
const settle=async(promise,budgetMs)=>{let timer;try{return await Promise.race([promise.then(value=>({value}),()=>({failed:true})),new Promise(done=>{timer=setTimeout(()=>done({late:true}),budgetMs);})]);}finally{clearTimeout(timer);}};

/** 🧾️ The roster and readiness facts of every origin of the store: platform from the mesh roster, host name from `ready.json`. */
async function originFactsV1(storeRoot){
 const facts=new Map(),fact=id=>{if(!facts.has(id))facts.set(id,{platform:null,host:null,addresses:[]});return facts.get(id);};
 const roster=join(storeRoot,"v1","fleet","mesh","roster"),origins=join(storeRoot,"v1","origins");
 const [entries,folders]=await Promise.all([readdir(roster).catch(()=>[]),readdir(origins,{withFileTypes:true}).catch(()=>[])]);
 await Promise.all([
  ...entries.filter(name=>name.endsWith(".json")&&ORIGIN.test(name.slice(0,-5))).map(async name=>{const row=await json(join(roster,name));if(row?.originId===name.slice(0,-5)){const entry=fact(row.originId);entry.platform=typeof row.platform==="string"?row.platform:null;entry.addresses=Array.isArray(row.addresses)?row.addresses.filter(address=>/^[0-9]{1,3}(\.[0-9]{1,3}){3}$/u.test(address)):[];}}),
  ...folders.filter(entry=>entry.isDirectory()&&ORIGIN.test(entry.name)).map(async entry=>{const ready=await json(join(origins,entry.name,"ready.json"));const row=fact(entry.name);if(typeof ready?.host==="string")row.host=ready.host.replace(/\.fritz\.box$|\.local$/u,"");if(row.platform===null&&typeof ready?.platform==="string")row.platform=ready.platform;})
 ]);
 return facts;
}

const identityRow=identity=>identity===null?null:{names:{computer:identity.names.computer??null,local:identity.names.local??null,host:identity.names.host??null},
 ipv4:identity.interfaces.flatMap(row=>row.ipv4),ipv6:identity.interfaces.flatMap(row=>row.ipv6),macs:identity.interfaces.map(row=>row.mac).filter(mac=>typeof mac==="string"),
 model:identity.hardware?.model??null,chip:identity.hardware?.chip??null,rustdeskId:identity.rustdeskId??null,atMs:time(identity.atMs)};

/** 🖥️ One row per fleet machine (schema `🧬️machines.json`): its fleet name, declared hardware and address, published identity, Shelly outlet and power draw, CPU, memory, disk and repo storage, each with its observation time, joined from the store by origin, and the consistency issues of names, outlet, address and RustDesk. Every reader has `budgetMs`; a late or failed one leaves its column empty and marks the answer `partial`. */
export async function readMachinesV1({storeRoot,observer=null,nowMs=Date.now(),staleMs=60000,budgetMs=5000,registry=readFleetRegistryV1(),bindings=(()=>{try{return readPlugBindingsV1().plugs;}catch{return {};}})(),readers={}}){
 const read={power:readFleetPowerV1,resources:readFleetResourcesV1,storage:readFleetStorageV1,identity:readFleetIdentitiesV1,...readers};
 const [facts,power,resources,storage,identities]=await Promise.all([settle(originFactsV1(storeRoot),budgetMs),settle(Promise.resolve().then(()=>read.power({storeRoot,nowMs,staleMs})),budgetMs),settle(Promise.resolve().then(()=>read.resources({storeRoot,nowMs,staleMs,budgetMs})),budgetMs),settle(Promise.resolve().then(()=>read.storage({storeRoot,nowMs})),budgetMs),settle(Promise.resolve().then(()=>read.identity({storeRoot})),budgetMs)]);
 const known=facts.value??new Map(),plugs=power.value?.machines??{},hosts=resources.value?.machines??{},disks=storage.value?.machines??{},published=identities.value??{},declared=registry.machines;
 const ids=[...new Set([...known.keys(),...Object.keys(plugs),...Object.keys(hosts),...Object.keys(disks),...Object.keys(published),...Object.keys(declared)])].filter(id=>ORIGIN.test(id)).sort((left,right)=>left.localeCompare(right,"en"));
 const fact=id=>known.get(id)??{platform:null,host:null,addresses:[]},identityOf=id=>published[id]??null;
 const duplicates=duplicateHostNamesV1(Object.fromEntries(ids.map(id=>[id,identityOf(id)===null?(fact(id).host===null?[]:[fact(id).host]):[identityOf(id).names.computer,identityOf(id).names.local,identityOf(id).names.host].filter(name=>typeof name==="string")])));
 const machines=ids.map(origin=>{
  const {platform,host:seen,addresses}=fact(origin),plug=plugs[origin],host=hosts[origin],disk=disks[origin],identity=identityOf(origin),plan=declared[origin],outlet=plug===undefined?undefined:(power.value?.outlets??[]).find(row=>row.device===plug.device&&row.channel===plug.channel);
  return {origin,fleetName:plan?.name??`semio-${origin}`,platform,host:seen,fresh:host?.fresh===true,
   declared:plan===undefined?null:{hardware:plan.hardware??null,ipv4:plan.ipv4??null},
   identity:identityRow(identity),
   issues:machineIssuesV1({origin,platform:identity?.platform??platform,declared:plan,identity,host:seen,addresses,outlet:plug===undefined?null:{label:plug.label??null,host:outlet?.host??null,channel:plug.channel,verified:plug.source!=="calibration"&&bindings[origin]?.evidence?.method!=="correlation"},duplicate:duplicates[origin],nowMs}),
   power:plug===undefined?null:{device:plug.device,channel:plug.channel,label:plug.label??null,on:typeof plug.on==="boolean"?plug.on:null,watts:typeof plug.watts==="number"&&plug.watts>=0?plug.watts:null,atMs:time(plug.atMs),source:plug.source==="calibration"?"calibration":"binding"},
   cpu:host?.cpu===undefined?null:{busy:typeof host.cpu.busy==="number"?Math.min(1,Math.max(0,host.cpu.busy)):null,load:typeof host.cpu.load==="number"&&host.cpu.load>=0?host.cpu.load:null,cores:Number.isSafeInteger(host.cpu.cores)&&host.cpu.cores>0?host.cpu.cores:null,atMs:time(host.atMs)},
   memory:host?.memory===undefined?null:{totalBytes:bytes(host.memory.totalBytes),usedBytes:bytes(host.memory.usedBytes),pressure:typeof host.memory.pressure==="string"||typeof host.memory.pressure==="number"?host.memory.pressure:null,atMs:time(host.atMs)},
   disk:(measured=>measured===undefined?null:{freeBytes:bytes(measured.disk.freeBytes),totalBytes:bytes(measured.disk.totalBytes),atMs:time(measured.atMs)})([host,disk].find(row=>bytes(row?.disk?.freeBytes)!==null)??(host?.disk===undefined?undefined:host)),
   storage:disk?.storage===undefined?null:{totalBytes:bytes(disk.storage.totalBytes),cacheBytes:bytes(disk.storage.cacheBytes),atMs:time(disk.atMs)}};
 });
 const outlets=(power.value?.outlets??[]).map(row=>({device:row.device,channel:row.channel,label:row.label??null,on:typeof row.on==="boolean"?row.on:null,watts:typeof row.watts==="number"&&row.watts>=0?row.watts:null,atMs:time(row.atMs),origin:typeof row.origin==="string"?row.origin:null}));
 return {version:1,observedAtMs:nowMs,observer,partial:[facts,power,resources,storage,identities].some(result=>result.value===undefined)||resources.value?.partial===true,machines,outlets};
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [storeRoot]=process.argv.slice(2);
 if(storeRoot===undefined){process.exitCode=2;}
 else process.stdout.write(`${JSON.stringify(await readMachinesV1({storeRoot:resolve(storeRoot)}))}\n`,()=>process.exit(0));
}
