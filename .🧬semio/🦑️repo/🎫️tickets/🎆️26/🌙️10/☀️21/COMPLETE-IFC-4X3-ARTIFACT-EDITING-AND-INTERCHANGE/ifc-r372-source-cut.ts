/** 🛡️ Admits the pinned R370 source cut for a future two-file R372 delta. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {isAbsolute,join,relative,resolve,sep} from "node:path";

const root=process.cwd(),receipt=readFileSync(resolve(import.meta.dirname,"ifc-r372-predecessor.json"));
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(digest(receipt),"cea91a9881c5b7e1cb82e65250ff67e062abbc223cf338da3569cf4430d71d9c");
const predecessor=JSON.parse(receipt.toString("utf8")) as {version:number;scope:string;files:{file:string;after:string;bytes:number}[]};
assert.equal(predecessor.version,1);assert.equal(predecessor.scope,"ifc-standalone-signed-texture-repeat");
assert.equal(predecessor.files.length,21);assert.equal(new Set(predecessor.files.map(row=>row.file)).size,21);
const prototype="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/";
const retired=["ifc-axis-aligned-advanced-cap.ts","ifc-straight-advanced-boundary.ts"].map(name=>resolve(prototype,name));
export type SourceReader=(path:string)=>string|undefined;

/** 📚 Captures every named predecessor postimage and both required retirements. */
export function captureR372Predecessor(read:SourceReader):Map<string,string>|undefined{
 if(retired.some(path=>read(path)!==undefined))return;
 const result=new Map<string,string>();
 for(const row of predecessor.files){const path=resolve(row.file),text=read(path);
  if(text===undefined||Buffer.byteLength(text)!==row.bytes||digest(text)!==row.after)return;
  result.set(path,text);
 }
 return result;
}

/** 🔐 Reads ordinary files without following a symbolic-link path component. */
export function readR372Ordinary(path:string):string|undefined{
 const local=relative(root,path);assert.ok(!isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep)&&path.length<=256);
 let current=root;
 for(const part of local.split(sep)){current=join(current,part);const stat=lstatSync(current,{throwIfNoEntry:false});
  if(!stat)return undefined;assert.ok(!stat.isSymbolicLink(),"Symbolic-link source path");}
 const stat=lstatSync(path);assert.ok(stat.isFile());return readFileSync(path,"utf8");
}
