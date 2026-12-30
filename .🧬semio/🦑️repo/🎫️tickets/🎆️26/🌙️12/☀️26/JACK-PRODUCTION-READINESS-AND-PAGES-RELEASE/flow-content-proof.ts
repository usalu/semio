import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {join} from "node:path";

export type FlowContentFileV1=Readonly<{path:string;bytes:number;sha256:string}>;
export type FlowContentReceiptV1=Readonly<{schema:"semio.flow.browser-content/v1";mode:"release";owner:string;files:readonly FlowContentFileV1[];sha256:string}>;

/** 🧾️ Canonical content data; only an issued producer or reader may supply its observed rows. */
export function flowContentReceiptV1(owner:string,files:readonly FlowContentFileV1[]):FlowContentReceiptV1{
 if(typeof owner!=="string"||owner.length<1||owner.length>1024||!Array.isArray(files)||files.length<1||files.length>1024)throw Error("Finite Flow content required");
 const seen=new Set<string>(),rows=files.map(row=>{
  if(!row||typeof row.path!=="string"||row.path.length<1||row.path.length>160||row.path.split("/").some(part=>!part||part==="."||part===".."||part.includes("\\")||part.includes("\0"))||!Number.isSafeInteger(row.bytes)||row.bytes<0||typeof row.sha256!=="string"||!/^[a-f0-9]{64}$/.test(row.sha256)||seen.has(row.path))throw Error("Distinct portable Flow content rows required");
  seen.add(row.path);return Object.freeze({path:row.path,bytes:row.bytes,sha256:row.sha256});
 }).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
 const body={schema:"semio.flow.browser-content/v1" as const,mode:"release" as const,owner,files:Object.freeze(rows)},sha256=createHash("sha256").update(JSON.stringify(body)).digest("hex");return Object.freeze({...body,sha256});
}

/** 📦️ Projects the publisher's reserved metadata marker out of its product roster. */
export function flowPublishedContentReceiptV1(owner:string,files:readonly FlowContentFileV1[]):FlowContentReceiptV1{
 if(!Array.isArray(files)||files.filter(row=>row?.path===".semio-artifact.json").length!==1)throw Error("Exactly one publication marker required");
 return flowContentReceiptV1(owner,files.filter(row=>row.path!==".semio-artifact.json"));
}

/** 🔍️ Compares complete canonical content, never treating data as a custody capability. */
export function matchFlowContentReceiptV1(a:FlowContentReceiptV1,b:FlowContentReceiptV1):boolean{
 for(const value of [a,b])if(JSON.stringify(value)!==JSON.stringify(flowContentReceiptV1(value.owner,value.files)))throw Error("Canonical Flow content receipt required");
 return a.sha256===b.sha256&&JSON.stringify(a)===JSON.stringify(b);
}

/** 👓️ Inspects the entire roster while its issued reader remains held and rechecks it before return. */
export async function inspectFlowHeldContentV1(artifact:Readonly<{path:string;owner:string;files:readonly string[];control:Readonly<{signal:AbortSignal}>;recheck():Promise<void>}>):Promise<FlowContentReceiptV1>{
 await artifact.recheck();const rows:FlowContentFileV1[]=[];
 for(const path of artifact.files){artifact.control.signal.throwIfAborted();const hash=createHash("sha256");let bytes=0;for await(const chunk of createReadStream(join(artifact.path,path),{signal:artifact.control.signal})){hash.update(chunk);bytes+=chunk.length;if(!Number.isSafeInteger(bytes))throw Error("Flow artifact size overflow")}rows.push({path,bytes,sha256:hash.digest("hex")})}
 await artifact.recheck();return flowContentReceiptV1(artifact.owner,rows);
}
