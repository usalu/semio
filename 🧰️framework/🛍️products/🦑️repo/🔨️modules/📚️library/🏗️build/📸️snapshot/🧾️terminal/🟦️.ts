import {createHash} from "node:crypto";
import {lstatSync} from "node:fs";
import {lstat,open,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🎟️ Correlates one snapshot parent and its one test-file child. */
export type SnapshotTerminalRequestV1=Readonly<{version:1;token:string;scope?:"held"}>;
/** 🧾️ Binds a successful child result to the held snapshot it ran on. */
export type SnapshotTerminalV1=Readonly<{version:1;token:string;snapshotDigest:string;resultSha256:string;receiptsDigest?:string;receiptCount?:number}>;
export const SNAPSHOT_TERMINAL_REQUEST_ENV_V1="SEMIO_SNAPSHOT_TERMINAL_REQUEST";
const token=/^[a-f0-9]{32}$/u,digest=/^sha256:[a-f0-9]{64}$/u,hash=/^[a-f0-9]{64}$/u;
const object=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
const keys=(value:Record<string,unknown>,expected:string)=>Object.keys(value).sort().join(",")===expected;

/** 🔐️ Reads the closed nonce request. */
export function snapshotTerminalRequestV1(value:unknown):SnapshotTerminalRequestV1{
 if(!object(value)||!(keys(value,"token,version")||keys(value,"scope,token,version")&&value.scope==="held")||value.version!==1||typeof value.token!=="string"||!token.test(value.token))throw refuseBuildV1("invalid","snapshot.closed-snapshot-terminal-request-required");
 return Object.freeze({version:1,token:value.token,...value.scope==="held"?{scope:"held" as const}:{}});
}

/** 📥️ Reads the optional explicit request from the process environment. */
export function snapshotTerminalRequestOfV1(environment:Readonly<Record<string,string|undefined>>):SnapshotTerminalRequestV1|undefined{
 const wire=environment[SNAPSHOT_TERMINAL_REQUEST_ENV_V1];return wire===undefined?undefined:snapshotTerminalRequestV1(JSON.parse(wire));
}

/** ⚖️ Issues only a successful child result bound to the same consistent root snapshot: the result belongs to the digest it names, so edits a peer makes to the live tree while the child ran (the live verdict of the run, information only) never withdraw it. */
export function snapshotTerminalIssueV1(request:SnapshotTerminalRequestV1,receipt:Readonly<{mode:string;consistent:boolean;digest:string}>,child:unknown,code:number):SnapshotTerminalV1{
 const held=request.scope==="held",shape=object(child)&&(held?keys(child,"resultSha256,snapshotDigest,token,version"):keys(child,"receiptCount,receiptsDigest,resultSha256,snapshotDigest,token,version"));
 if(receipt.mode!=="root"||!receipt.consistent||!digest.test(receipt.digest)||code!==0||!shape||!object(child)||child.version!==1||child.token!==request.token||child.snapshotDigest!==receipt.digest||typeof child.resultSha256!=="string"||!hash.test(child.resultSha256)||!held&&(typeof child.receiptsDigest!=="string"||!hash.test(child.receiptsDigest)||!Number.isSafeInteger(child.receiptCount)||Number(child.receiptCount)<1))throw refuseBuildV1("invalid","snapshot.held-root-snapshot-and-matching-successful-child");
 return Object.freeze({version:1,token:request.token,snapshotDigest:receipt.digest,resultSha256:child.resultSha256,...held?{}:{receiptsDigest:child.receiptsDigest as string,receiptCount:Number(child.receiptCount)}});
}

const file=(directory:string,request:SnapshotTerminalRequestV1,kind:"child"|"terminal"|"owner")=>{if(!isAbsolute(directory))throw refuseBuildV1("invalid","snapshot.absolute-snapshot-terminal-directory-required");const root=resolve(directory),info=lstatSync(root);if(info.isSymbolicLink()||!info.isDirectory())throw refuseBuildV1("invalid","snapshot.physical-snapshot-terminal-directory-required");return join(root,"snapshot-"+kind+"-"+request.token+".json");};

/** 🔗️ Hashes sorted file and receipt identities from the exact successful JSON result. */
export function snapshotReceiptSetV1(request:SnapshotTerminalRequestV1,result:string):Readonly<{receiptsDigest:string;receiptCount:number}>{
 const document:unknown=JSON.parse(result);if(!object(document)||document.status!=="passed"||!Array.isArray(document.files)||document.files.length===0)throw refuseBuildV1("invalid","snapshot.successful-cargo-result-with-receipts-required");
 const rows:[string,string,string][]=[],seen=new Set<string>();
 for(const value of document.files){
  if(!object(value)||typeof value.file!=="string"||!value.file||seen.has(value.file)||!object(value.provisionalCargoReceipt))throw refuseBuildV1("invalid","snapshot.unique-provisional-cargo-receipts-required");
  const receipt=value.provisionalCargoReceipt;if(receipt.version!==1||receipt.token!==request.token||typeof receipt.sha256!=="string"||!hash.test(receipt.sha256)||receipt.name!=="cargo-provisional-"+request.token+"-"+receipt.sha256.slice(0,12)+".json")throw refuseBuildV1("invalid","snapshot.matching-provisional-cargo-receipt-required");
  seen.add(value.file);rows.push([value.file,receipt.name,receipt.sha256]);
 }
 rows.sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])));
 return Object.freeze({receiptsDigest:createHash("sha256").update(JSON.stringify(rows)).digest("hex"),receiptCount:rows.length});
}

/** 📤️ The child binds the exact emitted JSON result to the received root cut. */
export async function writeSnapshotChildV1(request:SnapshotTerminalRequestV1,directory:string,snapshotDigest:string,result:string):Promise<void>{
 if(!digest.test(snapshotDigest))throw refuseBuildV1("invalid","snapshot.held-snapshot-digest-required");
 let receipts:Readonly<{receiptsDigest:string;receiptCount:number}>|undefined;
 if(request.scope==="held"){
  const document:unknown=JSON.parse(result);if(!object(document)||document.status!=="passed"||!Array.isArray(document.files)||document.files.length!==1)throw refuseBuildV1("invalid","snapshot.one-successful-held-cargo-test-required");
  const row=document.files[0];if(!object(row)||row.mode!=="cargo"||row.status!=="passed"||!Number.isSafeInteger(row.pass)||Number(row.pass)<=0||row.fail!==0||row.shared===true||row.ranOn!=null||row.unverified)throw refuseBuildV1("invalid","remote-execution.actual-local-cargo-test-required");
 }else receipts=snapshotReceiptSetV1(request,result);
 await writeFile(file(directory,request,"child"),JSON.stringify({version:1,token:request.token,snapshotDigest,resultSha256:createHash("sha256").update(result).digest("hex"),...receipts}),{flag:"wx",mode:0o600});
}

/** 📮️ The snapshot owner publishes the validated result once the held snapshot is proven unchanged. */
export async function publishSnapshotTerminalV1(request:SnapshotTerminalRequestV1,directory:string,receipt:Readonly<{mode:string;consistent:boolean;digest:string}>,code:number):Promise<SnapshotTerminalV1>{
 const path=file(directory,request,"child");
 try{
  const info=await lstat(path);if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>4096)throw refuseBuildV1("invalid","snapshot.bounded-private-snapshot-child-required");
  const child=JSON.parse(await readFile(path,"utf8")),terminal=snapshotTerminalIssueV1(request,receipt,child,code);
  await writeFile(file(directory,request,"terminal"),JSON.stringify(terminal),{flag:"wx",mode:0o600});return terminal;
 }finally{await rm(path,{force:true});}
}

/** 🗑️ Removes an unconsumed child acknowledgment after any terminal failure. */
export async function discardSnapshotChildV1(request:SnapshotTerminalRequestV1,directory:string):Promise<void>{await rm(file(directory,request,"child"),{force:true});}

/** 🧹️ Retires only provisional files belonging to a refused snapshot request. */
export async function discardSnapshotProvisionalV1(request:SnapshotTerminalRequestV1,directory:string,terminalPublished:boolean):Promise<void>{
 const root=resolve(directory);file(directory,request,"child");const pattern=new RegExp("^cargo-provisional-"+request.token+"-[a-f0-9]{12}\\.json$","u");
 for(const name of await readdir(root))if(pattern.test(name))await rm(join(root,name),{force:true});
 if(terminalPublished){await rm(file(directory,request,"terminal"),{force:true});await rm(join(root,"snapshot-native-"+request.token+".json"),{force:true});}
}

/** 🔒️ Reserves a fresh token namespace without replacing a previous result. */
export async function reserveSnapshotTerminalV1(request:SnapshotTerminalRequestV1,directory:string):Promise<()=>Promise<void>>{
 const owner=file(directory,request,"owner"),handle=await open(owner,"wx",0o600);await handle.close();
 try{const names=await readdir(resolve(directory)),prefix="cargo-provisional-"+request.token+"-";if(names.some(name=>name==="snapshot-child-"+request.token+".json"||name==="snapshot-terminal-"+request.token+".json"||name==="snapshot-native-"+request.token+".json"||name.startsWith(prefix)))throw refuseBuildV1("failed","snapshot.snapshot-terminal-token-already-used");}
 catch(error){await rm(owner,{force:true});throw error;}
 return async()=>{await rm(owner,{force:true});};
}
