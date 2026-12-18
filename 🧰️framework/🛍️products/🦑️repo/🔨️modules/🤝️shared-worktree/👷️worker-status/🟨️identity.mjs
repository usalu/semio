import {execFile} from "node:child_process";
import {randomUUID} from "node:crypto";
import {existsSync} from "node:fs";
import {mkdir,readFile,readdir,rename,rm,statfs,writeFile} from "node:fs/promises";
import {cpus,hostname,networkInterfaces,totalmem} from "node:os";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const ORIGIN=/^[a-z0-9][a-z0-9-]{0,39}$/u,RUSTDESK_ID=/^[0-9]{6,12}$/u,ZERO_MAC="00:00:00:00:00:00";

/** ⏱️ The rules of the identity record: it is republished every `publishMs`, counts as stale after `staleMs`, and every external command gets at most `commandMs`. */
export const identityPolicyV1=Object.freeze({publishMs:600000,staleMs:1800000,commandMs:8000});

/** 🪪️ The fleet name of an origin, `semio-<origin>`, the same rule as `fleetNameV1` of `🗺️topology/🧭️addresses/🟦️.ts`. */
export const identityFleetNameV1=origin=>`semio-${origin}`;

/** 📂️ Where the identity of an origin lives: `<store>/v1/origins/<origin>/identity.json`. */
export const identityPathV1=(storeRoot,origin)=>join(storeRoot,"v1","origins",origin,"identity.json");

/** 🏃️ Runs one command and returns its trimmed standard output, `null` when it is missing, fails or exceeds `timeoutMs`; the environment is passed on, nothing is read from the shell. */
export const runCommandV1=(command,args,timeoutMs=identityPolicyV1.commandMs)=>new Promise(done=>{
 try{execFile(command,args,{timeout:timeoutMs,windowsHide:true,maxBuffer:4*1048576,encoding:"utf8"},(error,stdout)=>done(error===null?String(stdout).trim():null));}catch{done(null);}
});

const clean=value=>typeof value==="string"&&value.trim().length>0?value.trim():null;
const natural=value=>Number.isSafeInteger(value)&&value>=0?value:null;
const parse=text=>{try{return JSON.parse(text);}catch{return null;}};
const read=async file=>{try{return await readFile(file,"utf8");}catch{return null;}};
const first=values=>values.map(clean).find(value=>value!==null)??null;

const hardwareMacsV1=text=>{const found={};let device=null;for(const line of String(text??"").split("\n")){const named=line.match(/^Device:\s*(\S+)\s*$/u),mac=line.match(/^Ethernet Address:\s*((?:[0-9a-f]{2}:){5}[0-9a-f]{2})\s*$/iu);if(named)device=named[1];else if(mac&&device!==null)found[device]=mac[1].toLowerCase();}return found;};

const interfacesOf=(table,macs={})=>Object.entries(table).sort(([left],[right])=>left.localeCompare(right,"en")).map(([name,entries])=>{
 const rows=(entries??[]).filter(entry=>entry.internal!==true),mac=macs[name]??rows.map(entry=>String(entry.mac??"").toLowerCase()).find(value=>/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/u.test(value)&&value!==ZERO_MAC)??null;
 const of=family=>rows.filter(entry=>entry.family===family||entry.family===(family==="IPv4"?4:6)).map(entry=>String(entry.address).split("%")[0]).filter(address=>family==="IPv4"?!address.startsWith("169.254."):!/^fe[89ab]/iu.test(address));
 return {name,mac,ipv4:of("IPv4"),ipv6:of("IPv6")};
}).filter(row=>row.ipv4.length+row.ipv6.length>0);

const macosFacts=async run=>{
 const [computer,local,host,profile,version]=await Promise.all([run("scutil",["--get","ComputerName"]),run("scutil",["--get","LocalHostName"]),run("scutil",["--get","HostName"]),run("system_profiler",["SPHardwareDataType","-json"]),run("sw_vers",["-productVersion"])]);
 const row=parse(profile??"null")?.SPHardwareDataType?.[0]??{};
 return {names:{computer,local,host},model:first([row.machine_name===undefined?null:`${row.machine_name}${row.machine_model===undefined?"":` (${row.machine_model})`}`]),chip:row.chip_type,serial:row.serial_number,os:{name:"macOS",version}};
};

const linuxFacts=async(run,file,hostName,cpuModel)=>{
 const dmi=async name=>clean(await file(`/sys/class/dmi/id/${name}`));
 const [pretty,local,vendor,product,serial,release]=await Promise.all([run("hostnamectl",["--pretty"]),file("/etc/hostname"),dmi("sys_vendor"),dmi("product_name"),dmi("product_serial"),file("/etc/os-release")]);
 const fields=Object.fromEntries(String(release??"").split("\n").map(line=>line.match(/^([A-Z_]+)=("?)(.*)\2$/u)).filter(Boolean).map(([,key,,value])=>[key,value]));
 return {names:{computer:pretty,local,host:hostName},model:first([[vendor,product].filter(Boolean).join(" ")]),chip:cpuModel,serial,os:{name:fields.NAME,version:first([fields.VERSION_ID,fields.VERSION])}};
};

const WINDOWS_SCRIPT="$s=Get-CimInstance Win32_ComputerSystem;$b=Get-CimInstance Win32_BIOS;$c=Get-CimInstance Win32_Processor|Select-Object -First 1;$o=Get-CimInstance Win32_OperatingSystem;[pscustomobject]@{name=$s.Name;dns=$s.DNSHostName;vendor=$s.Manufacturer;model=$s.Model;serial=$b.SerialNumber;cpu=$c.Name;os=$o.Caption;version=$o.Version}|ConvertTo-Json -Compress";

const windowsFacts=async(run,environment)=>{
 const row=parse(await run("powershell",["-NoProfile","-NonInteractive","-Command",WINDOWS_SCRIPT])??"null")??{};
 return {names:{computer:environment.COMPUTERNAME,local:row.name,host:row.dns},model:first([[row.vendor,row.model].filter(Boolean).join(" ")]),chip:row.cpu,serial:row.serial,os:{name:row.os,version:row.version}};
};

/** 🖥️ The RustDesk ID of this machine from `rustdesk --get-id` (no root, never the password or the enc_id), `null` when RustDesk is missing, silent or answers anything but a numeric ID. */
export async function readRustdeskIdV1({platform,run=runCommandV1,environment=process.env}){
 const command=platform==="macos"?"/Applications/RustDesk.app/Contents/MacOS/RustDesk":platform==="windows"?join(environment.ProgramFiles??"C:\\Program Files","RustDesk","rustdesk.exe"):"rustdesk";
 const answer=await run(command,["--get-id"],5000);
 const id=String(answer??"").split(/\s+/u).filter(Boolean).pop();
 return id!==undefined&&RUSTDESK_ID.test(id)?id:null;
}

/** 🪪️ The identity of this machine (schema `🧬️identity.json`), from machine-local reads only. `run` and `files` are replaceable by tests. */
export async function readIdentityV1({origin,platform=process.platform==="darwin"?"macos":process.platform==="win32"?"windows":"linux",nowMs=Date.now(),run=runCommandV1,file=read,environment=process.env,interfaces=networkInterfaces(),memoryBytes=totalmem(),hostName=hostname(),cpuModel=cpus()[0]?.model,diskRoot=platform==="windows"?`${environment.SystemDrive??"C:"}\\`:"/"}){
 if(!ORIGIN.test(origin))throw Error(`Declared fleet origin required: ${origin}`);
 const [facts,rustdeskId,disk,macs]=await Promise.all([platform==="macos"?macosFacts(run):platform==="windows"?windowsFacts(run,environment):linuxFacts(run,file,hostName,cpuModel),readRustdeskIdV1({platform,run,environment}),statfs(diskRoot).then(row=>natural(row.blocks*row.bsize),()=>null),platform==="macos"?run("networksetup",["-listallhardwareports"]).then(hardwareMacsV1):{}]);
 return {version:1,origin,name:identityFleetNameV1(origin),platform,
  names:{computer:clean(facts.names.computer),local:clean(facts.names.local),host:clean(facts.names.host)},
  interfaces:interfacesOf(interfaces,macs),
  hardware:{model:clean(facts.model),chip:clean(facts.chip),memoryBytes:natural(memoryBytes),diskBytes:disk,serial:clean(facts.serial)},
  os:{name:clean(facts.os.name),version:clean(facts.os.version)},rustdeskId,atMs:nowMs};
}

/** 📣️ Publishes the identity atomically (temporary file, then rename) and returns the path. */
export async function publishIdentityV1({storeRoot,identity}){
 const path=identityPathV1(storeRoot,identity.origin),temporary=`${path}.${process.pid}-${randomUUID()}.tmp`;
 await mkdir(dirname(path),{recursive:true});
 try{await writeFile(temporary,`${JSON.stringify(identity,null,1)}\n`,{mode:0o644});await rename(temporary,path);}catch(error){await rm(temporary,{force:true}).catch(()=>{});throw error;}
 return path;
}

/** 📚️ The published identities of a store by origin; a record of another origin or version, or an unreadable one, is left out. */
export async function readFleetIdentitiesV1({storeRoot}){
 const folders=await readdir(join(storeRoot,"v1","origins"),{withFileTypes:true}).catch(()=>[]),found={};
 await Promise.all(folders.filter(entry=>entry.isDirectory()&&ORIGIN.test(entry.name)).map(async entry=>{
  const row=parse(await read(identityPathV1(storeRoot,entry.name))??"null");
  if(row?.version===1&&row.origin===entry.name&&Number.isSafeInteger(row.atMs)&&row.names&&Array.isArray(row.interfaces))found[entry.name]=row;
 }));
 return found;
}

/** 🔁️ Publishes the identity now and every `publishMs` until `signal` aborts; `target()` names the `{storeRoot, origin}` of this machine or `undefined` while it is unknown, and `failed` hears a failed round. */
export function startIdentityPublisherV1({target,signal,policy=identityPolicyV1,failed=()=>{},read=readIdentityV1,publish=publishIdentityV1}){
 const round=async()=>{
  const where=target();
  if(where?.storeRoot===undefined||where.origin===undefined||signal?.aborted===true)return;
  try{await publish({storeRoot:where.storeRoot,identity:await read({origin:where.origin})});}catch(error){failed(error);}
 };
 const timer=setInterval(()=>void round(),policy.publishMs);
 timer.unref();
 signal?.addEventListener("abort",()=>clearInterval(timer),{once:true});
 return round();
}

const machineOf=start=>{
 for(let folder=resolve(start);;folder=dirname(folder)){
  const file=join(folder,".cache","f","machine.json");
  if(existsSync(file))return file;
  if(dirname(folder)===folder)return null;
 }
};

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [storeRoot,...flags]=process.argv.slice(2);
 if(storeRoot===undefined||storeRoot.startsWith("--")){process.stderr.write("usage: identity.mjs <storeRoot> [--publish] [--origin <origin>]\n");process.exitCode=2;}
 else{
  const named=flags.indexOf("--origin"),file=machineOf(process.env.SEMIO_WORKSPACE_ROOT??process.cwd());
  const origin=named>=0?flags[named+1]:parse(await read(file??"")??"null")?.originId;
  if(typeof origin!=="string"||!ORIGIN.test(origin)){process.stderr.write("No origin: pass --origin or run inside the worktree with .cache/f/machine.json\n");process.exitCode=2;}
  else{
   const identity=await readIdentityV1({origin});
   if(flags.includes("--publish"))await publishIdentityV1({storeRoot:resolve(storeRoot),identity});
   process.stdout.write(`${JSON.stringify(identity,null,1)}\n`,()=>process.exit(0));
  }
 }
}
