/** 🧰️ A deterministic synthetic workspace of owners, each with its own observation rows of every shape (flat file stamps, listings, analysis rows with nested rows, booleans, null, text, numbers, non-ASCII paths) and the rows every owner shares.
 * @see ../🟦️.ts */
import {createHash} from "node:crypto";

export type Row={kind:string;path:string;fact:unknown};
const flat=(seed:number)=>({size:seed*7+1,mtimeMs:1700000000000+seed*13.25,ctimeMs:1700000000000+seed*13.5,ino:100000+seed,sha256:createHash("sha256").update("f"+seed).digest("hex")});
const rowOf=(owner:string,at:number,seed:number):Row=>{
 const path="/w/"+owner+"/src/é😀-"+at+".ts";
 switch(at%6){
  case 0:return{kind:"file",path,fact:flat(seed)};
  case 1:return{kind:"readdir",path,fact:["a-"+seed,"b-"+seed,"é"]};
  case 2:return{kind:"analysis",path,fact:{provider:"p",revision:"r"+(seed%3),source:flat(seed+1),resultSha256:createHash("sha256").update("a"+seed).digest("hex"),nestedObservations:[{kind:"file",path:path+".a",fact:flat(seed+2)},{kind:"readdir",path:path+".d",fact:["x"]}]}};
  case 3:return{kind:"exists",path,fact:seed%2===0?true:seed%3===0?null:false};
  case 4:return{kind:"env",path,fact:seed%5===0?"":"v-"+seed};
  default:return{kind:"mtime",path,fact:seed*0.5};
 }
};
export const workspace=(owners:number,rowsPer:number,shared:number)=>{
 const sharedRows=Array.from({length:shared},(_,at)=>rowOf("shared",at,at));
 return Array.from({length:owners},(_,owner)=>{
  const name="owner-"+owner;
  return{suffix:name+"\0[[],[]]",facts:{name,project:{targets:Array.from({length:6},(_,at)=>"t"+at)}},rows:[...Array.from({length:rowsPer},(_,at)=>rowOf(name,at,owner*rowsPer+at)),...sharedRows]};
 });
};
