//! 🧷️ Detached bounded projection of already checked Cargo.lock postimages into patch text.
import {createHash} from "node:crypto";
export type Row={path:string;pre:string;post:string};
export type Create={path:string;pre:null;post:string;content:string};
export type Input={path:string;sha256:string};
export type Descriptor={version:1;lane:string;patch:string;patchSha256:string;files:readonly Row[];creates?:readonly Create[];inputs?:readonly Input[]};
export type Lock={path:string;before:Uint8Array;after:Uint8Array};
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
type Line={text:string;newline:boolean};
function lines(bytes:Uint8Array):Line[]{const s=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes);if(!s)return [];const rows=s.split("\n"),end=s.endsWith("\n");if(end)rows.pop();return rows.map((text,index)=>({text,newline:index<rows.length-1||end}));}
function same(a:Line,b:Line){return a.text===b.text&&a.newline===b.newline}
function section(path:string,before:Uint8Array,after:Uint8Array,signal?:AbortSignal):string {
 const a=lines(before),b=lines(after);let start=0,end=0;
 while(start<a.length&&start<b.length&&same(a[start]!,b[start]!)){if((start&4095)===0)signal?.throwIfAborted();start++}
 while(end<a.length-start&&end<b.length-start&&same(a[a.length-end-1]!,b[b.length-end-1]!)){if((end&4095)===0)signal?.throwIfAborted();end++}
 const old=a.slice(start,a.length-end),next=b.slice(start,b.length-end),oldAt=old.length?start+1:start,newAt=next.length?start+1:start;
 const row=(prefix:string,line:Line)=>prefix+line.text+"\n"+(line.newline?"":"\\ No newline at end of file\n");
 const output=[`diff --git a/${path} b/${path}\n--- a/${path}\n+++ b/${path}\n@@ -${oldAt},${old.length} +${newAt},${next.length} @@\n`];
 for(const [prefix,values] of [["-",old],["+",next]] as const)for(let i=0;i<values.length;i++){if((i&4095)===0)signal?.throwIfAborted();output.push(row(prefix,values[i]!));}
 return output.join("");
}
/** 🧾️ Produces a new descriptor and patch without mutating its inputs or publishing stage files. */
export function projectLocks(descriptor:Descriptor,patch:string,locks:readonly Lock[],limits:{maximumBytes:number;maximumEntries:number;maximumPathCharacters:number;maximumPathBytes:number},signal?:AbortSignal){
 signal?.throwIfAborted();if(hash(patch)!==descriptor.patchSha256)throw Error("patch digest changed");
 const names=new Set([...descriptor.files,...descriptor.creates??[],...descriptor.inputs??[]].map(row=>row.path));
 if(names.size!==descriptor.files.length+(descriptor.creates?.length??0)+(descriptor.inputs?.length??0))throw Error("overlapping stage paths");
 if(names.size+locks.length>limits.maximumEntries)throw Error("entry limit exceeded");
 const rows=[...descriptor.files];let text=patch,total=0;if(text&&!text.endsWith("\n"))throw Error("unterminated patch");
 for(const row of [...locks].sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0)){
  signal?.throwIfAborted();const p=row.path;if(!p.startsWith("✏️s/")||!p.endsWith("/Cargo.lock")||p.length>limits.maximumPathCharacters||Buffer.byteLength(p)>limits.maximumPathBytes||/[\s\\:\0]/u.test(p)||p.split("/").some(s=>!s||s==="."||s===".."))throw Error("invalid lock path");
  if(names.has(p))throw Error("overlapping lock path");names.add(p);
  total+=row.before.byteLength+row.after.byteLength;if(total>limits.maximumBytes)throw Error("lock bytes exceeded");
  const pre=hash(row.before),post=hash(row.after);if(pre===post)continue;
  text+=section(p,row.before,row.after,signal);if(Buffer.byteLength(text)>limits.maximumBytes)throw Error("patch bytes exceeded");rows.push({path:p,pre,post});
 }
 if(rows.length+(descriptor.creates?.length??0)+(descriptor.inputs?.length??0)>limits.maximumEntries)throw Error("entry limit exceeded");
 const patchSha256=hash(text),name=`lock-${patchSha256}.patch`;
 return {descriptor:{...descriptor,patch:name,patchSha256,files:rows},patch:text};
}
