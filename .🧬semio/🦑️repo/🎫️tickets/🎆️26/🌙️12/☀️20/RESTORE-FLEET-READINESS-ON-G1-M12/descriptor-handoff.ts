import {constants} from "node:fs";
import {open,lstat,type FileHandle} from "node:fs/promises";
import {createHash} from "node:crypto";
import {readVerifiedNativeExpectedV1} from "./native-policy-authority.ts";

type Facts={dev:bigint;ino:bigint;size:bigint;mode:bigint;mtimeNs:bigint;ctimeNs:bigint};
const same=(a:Facts,b:Facts)=>a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mode===b.mode&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
const fingerprint=async(file:FileHandle,limit:number)=>{
 const facts=await file.stat({bigint:true});
 if(!facts.isFile()||facts.size>BigInt(limit))throw Error("bounded regular file required");
 const hash=createHash("sha256"),buffer=Buffer.alloc(65536);
 let at=0;
 while(at<Number(facts.size)){
  const {bytesRead}=await file.read(buffer,0,Math.min(buffer.length,Number(facts.size)-at),at);
  if(!bytesRead)throw Error("short read");
  hash.update(buffer.subarray(0,bytesRead));at+=bytesRead;
 }
 if(!same(facts,await file.stat({bigint:true})))throw Error("changed descriptor");
 return {facts,sha256:hash.digest("hex")};
};

/** 🧪 Passes a verified descriptor to a trusted scratch observer, never an executable pathname. */
export async function inspectHandoff(path:string,authority:unknown,between:()=>Promise<void>,observer:(file:FileHandle)=>Promise<string>,limit=1048576){
 if(!Number.isSafeInteger(limit)||limit<1||limit>1048576||!constants.O_NOFOLLOW)return {accepted:false};
 let file:FileHandle|undefined;
 try{
  const first=readVerifiedNativeExpectedV1(authority);
  if(!first)return {accepted:false};
  file=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW);
  const before=await fingerprint(file,limit);
  if(before.sha256!==first.binarySha256)return {accepted:false};
  await between();
  const after=await fingerprint(file,limit),named=await lstat(path,{bigint:true});
  if(!named.isFile()||!same(before.facts,after.facts)||!same(after.facts,named)||after.sha256!==first.binarySha256)return {accepted:false};
  const current=readVerifiedNativeExpectedV1(authority);
  if(!current||current!==first)return {accepted:false};
  const seen=await observer(file);
  return {accepted:seen===first.binarySha256};
 }catch{return {accepted:false};}finally{await file?.close();}
}
