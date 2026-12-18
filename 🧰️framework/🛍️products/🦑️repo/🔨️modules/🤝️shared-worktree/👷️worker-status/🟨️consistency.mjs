import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {identityFleetNameV1,identityPolicyV1} from "./🟨️identity.mjs";

const here=dirname(fileURLToPath(import.meta.url));
const texts=JSON.parse(readFileSync(join(here,"📖️issues.json"),"utf8"));
const label=name=>String(name).split(".")[0].toLowerCase();

/** 🧾️ The declared fleet registry `🔣️fleet.json` (schema `🧬️fleet.json`), `{}` machines when it cannot be read. */
export function readFleetRegistryV1(file=join(here,"🔣️fleet.json")){
 try{const value=JSON.parse(readFileSync(file,"utf8"));return value?.version===1&&typeof value.machines==="object"&&value.machines!==null?value:{version:1,machines:{}};}catch{return {version:1,machines:{}};}
}

/** 🗣️ One issue of `🧬️machines.json`: its typed key, both texts rendered with `values`, and the exact command that fixes it, or `null`. */
export function machineIssueV1(key,values={},fix=null){
 const fill=text=>text.replace(/\{(\w+)\}/gu,(_,name)=>String(values[name]));
 return {key,en:fill(texts[key].en),de:fill(texts[key].de),fix};
}

/** 🛠️ The command that gives the operating system of `platform` the fleet name. */
export function hostNameFixV1(platform,name){
 return platform==="macos"?["ComputerName","LocalHostName","HostName"].map(field=>`sudo scutil --set ${field} ${name}`).join(" && "):platform==="linux"?`sudo hostnamectl set-hostname ${name}`:platform==="windows"?`Rename-Computer -NewName ${name} -Force`:null;
}

/** 🛠️ The command that names the Shelly outlet `name`: a JSON-RPC POST of `Switch.SetConfig` to `http://<host>/rpc` (the GET form answers 500). */
export function outletNameFixV1(host,channel,name){
 return host===null?null:`curl -fsS -X POST "http://${host}/rpc" -d '{"id":1,"method":"Switch.SetConfig","params":{"id":${channel},"config":{"name":"${name}"}}}'`;
}

const namesOf=(identity,host)=>identity===null?(host===null?[]:[host]):[identity.names.computer,identity.names.local,identity.names.host].filter(name=>typeof name==="string");

/** 👯️ The origins by operating system name label that more than one origin uses: `{origin: {label, others}}`. */
export function duplicateHostNamesV1(observed){
 const owners=new Map();
 for(const [origin,names] of Object.entries(observed))for(const name of new Set(names.map(label)))owners.set(name,[...owners.get(name)??[],origin]);
 const found={};
 for(const [name,origins] of owners)if(origins.length>1)for(const origin of origins)found[origin]={label:name,others:origins.filter(other=>other!==origin).sort()};
 return found;
}

/** 🔎️ The issues of one machine, in a fixed order: identity, host name, duplicate, outlet, address, RustDesk. `host` is the operating system name seen in `ready.json` and is only used while no identity exists; `outlet` is `{label, host, channel, verified}` or `null`; an unverified binding (correlation or calibration evidence) is reported as `outlet-unverified` without a fix, never as a mismatch. */
export function machineIssuesV1({origin,platform,declared,identity,host,addresses,outlet,duplicate,nowMs,staleMs=identityPolicyV1.staleMs}){
 const expected=declared?.name??identityFleetNameV1(origin),issues=[];
 if(identity===null)issues.push(machineIssueV1("identity-missing"));
 else if(nowMs-identity.atMs>staleMs){const minutes=Math.floor((nowMs-identity.atMs)/60000);issues.push(machineIssueV1("identity-stale",{age:minutes<90?`${minutes} min`:`${Math.floor(minutes/60)} h`}));}
 const wrong=namesOf(identity,host).filter(name=>label(name)!==expected.toLowerCase());
 if(wrong.length>0)issues.push(machineIssueV1("host-name-mismatch",{observed:[...new Set(wrong)].join(", "),expected},hostNameFixV1(platform,expected)));
 if(duplicate!==undefined)issues.push(machineIssueV1("duplicate-host-name",{observed:duplicate.label,others:duplicate.others.join(", ")}));
 if(outlet!==null&&outlet.label!==expected)issues.push(outlet.verified?machineIssueV1("outlet-name-mismatch",{observed:outlet.label??"–",expected},outletNameFixV1(outlet.host,outlet.channel,expected)):machineIssueV1("outlet-unverified",{observed:outlet.label??"–",expected}));
 const seen=identity===null?addresses:identity.interfaces.flatMap(row=>row.ipv4);
 if(typeof declared?.ipv4==="string"&&seen.length>0&&!seen.includes(declared.ipv4))issues.push(machineIssueV1("ip-mismatch",{observed:seen.join(", "),expected:declared.ipv4}));
 if(identity!==null&&identity.rustdeskId===null)issues.push(machineIssueV1("rustdesk-missing"));
 return issues;
}
