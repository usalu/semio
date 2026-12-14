import {createHash} from "node:crypto";
import type {CargoDiscoveryFingerprintV1,CargoDiscoveryRowV1} from "../../🏗️native-build/📥️source/🎟️admission/🔎️probes/🖋️fingerprint/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔎️ A bounded record of admitted discovery facts, not a complete freshness receipt. */
export type WasmDiscoveryObservationV1=Readonly<{version:1;coverage:"admitted-discovery-only";sha256:string;absent:number;rows:readonly CargoDiscoveryRowV1[]}>;
const pathPattern=new RegExp(schema.definitions.path.pattern,"u"),fields=(value:object,expected:readonly string[])=>{const keys=Object.keys(value).sort();return keys.length===expected.length&&keys.every((key,index)=>key===expected[index]);};

/** 📖️ Reads only a complete canonical admitted-discovery observation or refuses malformed evidence. */
export function readWasmDiscoveryObservationV1(value:unknown):WasmDiscoveryObservationV1|undefined{
 if(value===undefined)return;
 if(!value||typeof value!=="object"||Array.isArray(value)||!fields(value,["absent","coverage","rows","sha256","version"]))throw Error("Closed WASM discovery observation required");
 const input=value as WasmDiscoveryObservationV1;
 if(input.version!==1||input.coverage!=="admitted-discovery-only"||typeof input.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(input.sha256)||!Number.isSafeInteger(input.absent)||input.absent<0||!Array.isArray(input.rows)||input.rows.length>schema.properties.rows.maxItems)throw Error("Finite WASM discovery observation required");
 const rows:CargoDiscoveryRowV1[]=[],hash=createHash("sha256");hash.update('{"version":1,"rows":[');let previous:Buffer|undefined,absent=0,bytes=22;
 for(const row of input.rows){
  if(!row||typeof row!=="object"||Array.isArray(row)||typeof row.path!=="string"||row.path.length<1||row.path.length>4096||Buffer.from(row.path,"utf8").toString("utf8")!==row.path||!pathPattern.test(row.path)||row.path.split("/").some((part:string)=>!part||part==="."||part===".."))throw Error("Canonical WASM discovery path required");
  const key=Buffer.from(row.path);if(previous&&Buffer.compare(previous,key)>=0)throw Error("Unique ordered WASM discovery paths required");previous=key;
  let actual:CargoDiscoveryRowV1;
  if(row.kind==="absent"&&fields(row,["kind","path"])) {actual=Object.freeze({path:row.path,kind:"absent"});absent++;}
  else if(row.kind==="file"&&fields(row,["bytes","digest","kind","path"])&&typeof row.digest==="string"&&/^[a-f0-9]{64}$/u.test(row.digest)&&Number.isSafeInteger(row.bytes)&&row.bytes>=0)actual=Object.freeze({path:row.path,kind:"file",digest:row.digest,bytes:row.bytes});
  else throw Error("Closed WASM discovery row required");
  const text=JSON.stringify(actual);bytes+=Buffer.byteLength(text)+1;if(bytes>1048576)throw Error("Bounded WASM discovery observation required");if(rows.length)hash.update(",");hash.update(text);rows.push(actual);
 }
 hash.update("]}");if(absent!==input.absent||hash.digest("hex")!==input.sha256)throw Error("Exact WASM discovery observation digest required");
 return Object.freeze({version:1,coverage:"admitted-discovery-only",sha256:input.sha256,absent,rows:Object.freeze(rows)});
}

/** 🧾️ Adds complete bounded admitted discovery DATA without claiming source or compiler freshness. */
export function renderWasmPackageManifestV1(base:Readonly<Record<string,unknown>>,discovery:CargoDiscoveryFingerprintV1|undefined,maximumBytes:number):string{
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1)throw Error("Finite WASM package manifest limit required");
 const clean={...base};delete clean.semioWasmDiscovery;
 const plain=JSON.stringify(clean,null,2)+"\n";
 if(Buffer.byteLength(plain)>maximumBytes)throw Error("WASM package manifest exceeds its byte limit");
 if(discovery){
  const receipt={version:1,coverage:"admitted-discovery-only",sha256:discovery.sha256,absent:discovery.rows.filter(row=>row.kind==="absent").length,rows:discovery.rows};
  const text=JSON.stringify({...clean,semioWasmDiscovery:receipt},null,2)+"\n";
  if(Buffer.byteLength(text)<=maximumBytes)return text;
 }
 return plain;
}
