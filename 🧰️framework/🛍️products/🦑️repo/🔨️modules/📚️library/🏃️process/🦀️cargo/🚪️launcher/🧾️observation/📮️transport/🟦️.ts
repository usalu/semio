import {createHash} from "node:crypto";
import {lstatSync} from "node:fs";
import {lstat,open,readFile,rm,writeFile} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";

/** 📮️ The private per-child Cargo receipt request carried in the issued process environment. */
export type CargoReceiptRequestV1=Readonly<{version:1;token:string}>;
/** 🧾️ A correlated completed receipt, provisional until the outer snapshot verdict succeeds. */
export type CargoReceiptReplyV1=Readonly<{version:1;token:string;sha256:string;receipt:Readonly<Record<string,unknown>>}>;
export const CARGO_RECEIPT_REQUEST_ENV_V1="SEMIO_CARGO_RECEIPT_REQUEST";
const tokenPattern=/^[a-f0-9]{32}$/u,digestPattern=/^[a-f0-9]{64}$/u,maximumBytes=128*1024*1024;
const object=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
const keys=(value:Record<string,unknown>,expected:string)=>Object.keys(value).sort().join(",")===expected;

/** 🔐️ Admits only the closed per-child nonce request. */
export function cargoReceiptRequestV1(value:unknown):CargoReceiptRequestV1{
 if(!object(value)||!keys(value,"token,version")||value.version!==1||typeof value.token!=="string"||!tokenPattern.test(value.token))throw Error("Closed Cargo receipt request required");
 return Object.freeze({version:1,token:value.token});
}

/** 🔗️ Accepts only the matching child receipt after its successful terminal exit. */
export function cargoReceiptReplyV1(request:CargoReceiptRequestV1,value:unknown,status:number):CargoReceiptReplyV1{
 if(status!==0||!object(value)||!keys(value,"receipt,sha256,token,version")||value.version!==1||value.token!==request.token||typeof value.sha256!=="string"||!digestPattern.test(value.sha256)||!object(value.receipt))throw Error("Matching successful Cargo receipt required");
 return Object.freeze({version:1,token:request.token,sha256:value.sha256,receipt:value.receipt});
}

const output=(directory:string,request:CargoReceiptRequestV1)=>{if(!isAbsolute(directory))throw Error("Absolute Cargo receipt directory required");const root=resolve(directory),info=lstatSync(root);if(info.isSymbolicLink()||!info.isDirectory())throw Error("Physical Cargo receipt directory required");return join(root,"cargo-receipt-"+request.token+".json");};
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 📤️ Copies the exact completed writer receipt into the requesting child channel under its nonce. */
export async function writeCargoReceiptReplyV1(request:CargoReceiptRequestV1,directory:string,receiptPath:string,signal?:AbortSignal):Promise<void>{
 signal?.throwIfAborted();const info=await lstat(receiptPath);if(!info.isFile()||info.isSymbolicLink()||info.size>maximumBytes)throw Error("Bounded physical Cargo receipt required");
 const receipt=JSON.parse(await readFile(receiptPath,{encoding:"utf8",...signal?{signal}:{}}));if(!object(receipt))throw Error("Cargo receipt object required");
 const text=JSON.stringify(receipt),reply={version:1,token:request.token,sha256:hash(text),receipt};
 await writeFile(output(directory,request),JSON.stringify(reply),{flag:"wx",mode:0o600,...signal?{signal}:{}});
}

/** 📥️ Reads and retires only the matching successful child reply. */
export async function readCargoReceiptReplyV1(request:CargoReceiptRequestV1,directory:string,status:number,signal?:AbortSignal):Promise<CargoReceiptReplyV1>{
 const path=output(directory,request);
 try{
  if(status!==0)throw Error("Successful Cargo child required");
  signal?.throwIfAborted();const info=await lstat(path);if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>maximumBytes+4096)throw Error("Bounded private Cargo reply required");
  const value=cargoReceiptReplyV1(request,JSON.parse(await readFile(path,{encoding:"utf8",...signal?{signal}:{}})),status);
  if(hash(JSON.stringify(value.receipt))!==value.sha256)throw Error("Cargo receipt transport digest differs");
  return value;
 }finally{await rm(path,{force:true});}
}

/** 🧰️ Restores an owned child request into the launcher callback without forwarding its nonce to Cargo. */
export function cargoReceiptLaunchV1(environment:Readonly<Record<string,string|undefined>>):Readonly<{environment:Readonly<Record<string,string|undefined>>;provenance?:Readonly<{consume:(path:string,control?:Readonly<{signal:AbortSignal}>)=>Promise<void>}>}>{
 const wire=environment[CARGO_RECEIPT_REQUEST_ENV_V1];if(wire===undefined)return{environment};
 if(!environment.SEMIO_SCRIPT_PROCESS_INVOCATION||!environment.SEMIO_TEST_ARTIFACT_DIR)throw Error("Original Cargo child receipt owner required");
 const request=cargoReceiptRequestV1(JSON.parse(wire)),directory=environment.SEMIO_TEST_ARTIFACT_DIR;output(directory,request);
 return{environment:{...environment,[CARGO_RECEIPT_REQUEST_ENV_V1]:undefined},provenance:{consume:async(path,control)=>writeCargoReceiptReplyV1(request,directory,path,control?.signal)}};
}

/** 🗑️ Retires an unconsumed reply after a failed or cancelled child. */
export async function discardCargoReceiptReplyV1(request:CargoReceiptRequestV1,directory:string):Promise<void>{await rm(output(directory,request),{force:true});}

/** 📦️ Publishes a provisional observation by the same token and its full content digest. */
export async function publishProvisionalCargoReceiptV1(request:CargoReceiptRequestV1,directory:string,reply:CargoReceiptReplyV1):Promise<Readonly<{version:1;token:string;sha256:string;name:string}>>{
 const admitted=cargoReceiptReplyV1(request,reply,0),text=JSON.stringify(admitted.receipt);if(Buffer.byteLength(text)>maximumBytes||hash(text)!==admitted.sha256)throw Error("Provisional Cargo receipt digest differs");
 const name="cargo-provisional-"+request.token+"-"+admitted.sha256.slice(0,12)+".json",path=join(resolve(directory),name);output(directory,request);const handle=await open(path,"wx",0o600);
 try{await handle.writeFile(text);await handle.close();}catch(error){await handle.close().catch(()=>undefined);await rm(path,{force:true});throw error;}
 return Object.freeze({version:1,token:request.token,sha256:admitted.sha256,name});
}
