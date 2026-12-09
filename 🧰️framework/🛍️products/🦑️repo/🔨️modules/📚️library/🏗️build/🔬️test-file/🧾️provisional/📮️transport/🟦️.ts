import {createHash} from "node:crypto";
import {lstatSync} from "node:fs";
import {lstat,open,readFile,rm} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";
import { refuseLibraryProcessV1 } from "../../../../🏃️process/📖️texts/🟦️.ts";

/** 📮️ The consumer side of the Cargo receipt hand-off of the test-file runner: the runner puts a per-child nonce request in the environment of `repo cargo`, the Rust verb writes the correlated reply into the artifact directory (`receipts::write_reply`, same bytes) and this module reads, verifies and retires it.
 * @see ../../../../🏃️process/🦀️cargo/🛤️native/🧾️receipts/🦀️.rs */
/** 📮️ The private per-child Cargo receipt request carried in the process environment. */
export type CargoReceiptRequestV1=Readonly<{version:1;token:string}>;
/** 🧾️ A correlated completed receipt, provisional until the outer snapshot verdict succeeds. */
export type CargoReceiptReplyV1=Readonly<{version:1;token:string;sha256:string;receipt:Readonly<Record<string,unknown>>}>;
export const CARGO_RECEIPT_REQUEST_ENV_V1="SEMIO_CARGO_RECEIPT_REQUEST";
const tokenPattern=/^[a-f0-9]{32}$/u,digestPattern=/^[a-f0-9]{64}$/u,maximumBytes=128*1024*1024;
const object=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
const keys=(value:Record<string,unknown>,expected:string)=>Object.keys(value).sort().join(",")===expected;

/** 🔐️ Admits only the closed per-child nonce request. */
export function cargoReceiptRequestV1(value:unknown):CargoReceiptRequestV1{
 if(!object(value)||!keys(value,"token,version")||value.version!==1||typeof value.token!=="string"||!tokenPattern.test(value.token))throw refuseLibraryProcessV1("invalid","cargo.closed-cargo-receipt-request-required");
 return Object.freeze({version:1,token:value.token});
}

/** 🔗️ Accepts only the matching child receipt after its successful terminal exit. */
export function cargoReceiptReplyV1(request:CargoReceiptRequestV1,value:unknown,status:number):CargoReceiptReplyV1{
 if(status!==0||!object(value)||!keys(value,"receipt,sha256,token,version")||value.version!==1||value.token!==request.token||typeof value.sha256!=="string"||!digestPattern.test(value.sha256)||!object(value.receipt))throw refuseLibraryProcessV1("invalid","cargo.matching-successful-cargo-receipt-required");
 return Object.freeze({version:1,token:request.token,sha256:value.sha256,receipt:value.receipt});
}

const output=(directory:string,request:CargoReceiptRequestV1)=>{if(!isAbsolute(directory))throw refuseLibraryProcessV1("invalid","cargo.absolute-cargo-receipt-directory-required");const root=resolve(directory),info=lstatSync(root);if(info.isSymbolicLink()||!info.isDirectory())throw refuseLibraryProcessV1("invalid","cargo.physical-cargo-receipt-directory-required");return join(root,"cargo-receipt-"+request.token+".json");};
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 📥️ Reads and retires only the matching successful child reply. */
export async function readCargoReceiptReplyV1(request:CargoReceiptRequestV1,directory:string,status:number,signal?:AbortSignal):Promise<CargoReceiptReplyV1>{
 const path=output(directory,request);
 try{
  if(status!==0)throw refuseLibraryProcessV1("invalid","cargo.successful-cargo-child-required");
  signal?.throwIfAborted();const info=await lstat(path);if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>maximumBytes+4096)throw refuseLibraryProcessV1("invalid","cargo.bounded-private-cargo-reply-required");
  const value=cargoReceiptReplyV1(request,JSON.parse(await readFile(path,{encoding:"utf8",...signal?{signal}:{}})),status);
  if(hash(JSON.stringify(value.receipt))!==value.sha256)throw refuseLibraryProcessV1("invalid","cargo.cargo-receipt-transport-digest-differs");
  return value;
 }finally{await rm(path,{force:true});}
}

/** 🗑️ Retires an unconsumed reply after a failed or cancelled child. */
export async function discardCargoReceiptReplyV1(request:CargoReceiptRequestV1,directory:string):Promise<void>{await rm(output(directory,request),{force:true});}

/** 📦️ Publishes a provisional observation by the same token and its full content digest. */
export async function publishProvisionalCargoReceiptV1(request:CargoReceiptRequestV1,directory:string,reply:CargoReceiptReplyV1):Promise<Readonly<{version:1;token:string;sha256:string;name:string}>>{
 const admitted=cargoReceiptReplyV1(request,reply,0),text=JSON.stringify(admitted.receipt);if(Buffer.byteLength(text)>maximumBytes||hash(text)!==admitted.sha256)throw refuseLibraryProcessV1("invalid","cargo.provisional-cargo-receipt-digest-differs");
 const name="cargo-provisional-"+request.token+"-"+admitted.sha256.slice(0,12)+".json",path=join(resolve(directory),name);output(directory,request);const handle=await open(path,"wx",0o600);
 try{await handle.writeFile(text);await handle.close();}catch(error){await handle.close().catch(()=>undefined);await rm(path,{force:true});throw error;}
 return Object.freeze({version:1,token:request.token,sha256:admitted.sha256,name});
}
