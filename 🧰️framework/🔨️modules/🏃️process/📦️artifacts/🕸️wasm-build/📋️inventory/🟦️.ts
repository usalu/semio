import {createHash} from "node:crypto";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../🔒️leases/🎛️control/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📄️ One completed package member observed through the producer's physical custody. */
export type WasmPackageInventoryFileV1=Readonly<{name:string;sha256:string;bytes:number}>;
/** 🧾️ Descriptive byte inventory: this carries no source freshness or publication authority. */
export type WasmPackageInventoryV1=Readonly<{version:1;files:readonly WasmPackageInventoryFileV1[];sha256:string}>;
const namePattern=new RegExp(schema.properties.files.items.properties.name.pattern,"u"),maximumFiles=schema.properties.files.maxItems,maximumBytes=schema.properties.files.items.properties.bytes.maximum;

/** 🧮️ Canonically orders exact physical output facts and hashes their versioned portable inventory. */
export async function captureWasmPackageInventoryV1(files:readonly WasmPackageInventoryFileV1[],control:ResourceLeaseControl):Promise<WasmPackageInventoryV1>{
 checkResourceLeaseControl(control);
 if(!Array.isArray(files)||files.length<1||files.length>maximumFiles)throw Error("Finite completed WASM inventory required");
 const rows:WasmPackageInventoryFileV1[]=[],names=new Set<string>();let bytes=0;
 for(const row of files){
  checkResourceLeaseControl(control);
  if(!row||typeof row.name!=="string"||row.name.length<1||row.name.length>256||Buffer.from(row.name,"utf8").toString("utf8")!==row.name||!namePattern.test(row.name)||names.has(row.name)||typeof row.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(row.sha256)||!Number.isSafeInteger(row.bytes)||row.bytes<0||row.bytes>maximumBytes-bytes)throw Error("Canonical finite WASM inventory member required");
  names.add(row.name);bytes+=row.bytes;rows.push(Object.freeze({name:row.name,sha256:row.sha256,bytes:row.bytes}));
  if(rows.length%128===0){await control.publish({resource:"wasm:output-inventory:"+JSON.stringify({files:rows.length,total:files.length}),mode:"shared",elapsedMs:0});await control.yieldContinuation();}
 }
 rows.sort((a,b)=>Buffer.compare(Buffer.from(a.name),Buffer.from(b.name)));checkResourceLeaseControl(control);
 const hash=createHash("sha256");hash.update('{"version":1,"files":[');
 for(const [index,row] of rows.entries()){if(index)hash.update(",");hash.update(JSON.stringify(row));if((index+1)%128===0){checkResourceLeaseControl(control);await control.yieldContinuation();}}
 hash.update("]}");checkResourceLeaseControl(control);
 return Object.freeze({version:1,files:Object.freeze(rows),sha256:hash.digest("hex")});
}
