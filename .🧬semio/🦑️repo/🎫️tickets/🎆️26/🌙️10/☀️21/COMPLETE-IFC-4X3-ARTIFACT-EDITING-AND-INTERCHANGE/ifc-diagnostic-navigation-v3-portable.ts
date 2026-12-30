import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import {updates as composed} from "./ifc-diagnostic-navigation-v3-shadow.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
export const updates=new Map<string,string>();
export const plan:{file:string;before:string;after:string;bytes:number}[]=[];
for(const [file,text] of composed){if(text.includes(import.meta.dirname))throw Error("absolute ticket import: "+file);const before=hash(readFileSync(file,"utf8")),after=hash(text);if(before===after)continue;updates.set(file,text);plan.push({file:relative(process.cwd(),file).split(sep).join("/"),before,after,bytes:Buffer.byteLength(text)});}
plan.sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:0);
