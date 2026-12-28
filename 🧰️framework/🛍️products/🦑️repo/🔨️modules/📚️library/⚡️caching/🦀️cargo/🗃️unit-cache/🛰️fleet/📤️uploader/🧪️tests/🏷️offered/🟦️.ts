import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import {markOfferedV1,offeredV1} from "../../🟦️.ts";

/** 🏷️ Contract: a unit counts as settled with the fleet cache for a limited time, and settling it again starts that time anew. */
const root=mkdtempSync(join(tmpdir(),"offered-"));afterAll(()=>rmSync(root,{recursive:true,force:true}));
const marker=(key:string)=>join(root,readdirSync(root,{recursive:true,encoding:"utf8"}).find(path=>path.endsWith(key))!);
vectors.cases.forEach((row,index)=>test(row.label,()=>{
 const key=index.toString(16).repeat(64),now=Date.now();
 if(row.settledAgoMs!==null){markOfferedV1(root,key);const at=(now-row.settledAgoMs)/1000;utimesSync(marker(key),at,at);}
 expect(offeredV1(root,key,now)).toBe(row.offered);
 markOfferedV1(root,key);expect(offeredV1(root,key)).toBe(true);
}));
