import {createHash} from "node:crypto";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔒️leases/🟦️.ts";
import type {CargoSourceDiscoveryProbeV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ Descriptive discovery identity; it carries no compiler or artifact custody. */
export type CargoDiscoveryRowV1=Readonly<{path:string;kind:"absent"}|{path:string;kind:"file";digest:string;bytes:number}>;
export type CargoDiscoveryFingerprintV1=Readonly<{version:1;sha256:string;paths:number;rows:readonly CargoDiscoveryRowV1[]}>;

/** 🌍️ Hashes exact observed discovery facts relative to one declared source root, or declines an unportable roster. */
export async function cargoDiscoveryFingerprintV1(root:string,probes:readonly CargoSourceDiscoveryProbeV1[],control:ResourceLeaseControl):Promise<CargoDiscoveryFingerprintV1|undefined>{
 checkResourceLeaseControl(control);
 if(!isAbsolute(root)||resolve(root)!==root||!Array.isArray(probes)||probes.length>schema.definitions.maximumPaths.const)return;
 const rows:CargoDiscoveryRowV1[]=[],seen=new Set<string>(),started=performance.now();let extent=22;
 for(const probe of probes){
  checkResourceLeaseControl(control);
  if(!probe||typeof probe.path!=="string"||!isAbsolute(probe.path)||resolve(probe.path)!==probe.path)return;
  const tail=relative(root,probe.path);
  if(!tail||isAbsolute(tail)||tail===".."||tail.startsWith(".."+sep))return;
  const path=tail.split(sep).join("/");
  if(path.length>4096||Buffer.from(path,"utf8").toString("utf8")!==path||/[\\:\u0000-\u001f\u007f]/u.test(path)||path.split("/").some(part=>!part||part==="."||part==="..")||seen.has(path))return;
  seen.add(path);
  let row:CargoDiscoveryRowV1;
  if(probe.kind==="absent")row={path,kind:"absent"};
  else if(probe.kind==="file"&&/^[a-f0-9]{64}$/u.test(probe.digest)&&Number.isSafeInteger(probe.bytes)&&probe.bytes>=0)row={path,kind:"file",digest:probe.digest,bytes:probe.bytes};
  else return;
  extent+=Buffer.byteLength(JSON.stringify(row))+1;if(extent>schema.definitions.maximumCanonicalBytes.const)return;rows.push(Object.freeze(row));
  if(rows.length%schema.definitions.checkpoint.const===0){await control.publish({resource:"cargo:discovery-fingerprint:"+JSON.stringify({paths:rows.length,total:probes.length}),mode:"shared",elapsedMs:performance.now()-started});await control.yieldContinuation();}
 }
 rows.sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
 checkResourceLeaseControl(control);
 const hash=createHash("sha256");hash.update('{"version":1,"rows":[');
 for(const [index,row] of rows.entries()){
  if(index)hash.update(",");hash.update(JSON.stringify(row));
  if((index+1)%schema.definitions.checkpoint.const===0){checkResourceLeaseControl(control);await control.yieldContinuation();}
 }
 hash.update("]}");checkResourceLeaseControl(control);
 return Object.freeze({version:1,sha256:hash.digest("hex"),paths:rows.length,rows:Object.freeze(rows)});
}
