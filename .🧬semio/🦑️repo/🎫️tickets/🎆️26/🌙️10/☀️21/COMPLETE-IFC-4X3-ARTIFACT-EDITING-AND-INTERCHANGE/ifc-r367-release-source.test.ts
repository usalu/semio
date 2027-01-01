/** 🧪 Verifies complete R366/R367 source states and rejects partial installs. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {updates as r366} from "./ifc-standalone-r366-portable";
import {updates as r367} from "./ifc-standalone-r367-portable";
import {readR367ReleaseSource} from "./ifc-r367-release-source";
import plan from "./ifc-r367-source-plan.json";
const rows=plan.files.map(row=>({...row,path:resolve(row.file)}));
const actual=(path:string)=>{try{return readFileSync(path,"utf8")}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
const pre=new Map(rows.map(row=>[row.path,actual(row.path)]));
const after366=new Map(pre);for(const [path,value] of r366)after366.set(path,value);for(const row of rows)if(row.after===null)after366.delete(row.path);
const installed=new Map<string,string|undefined>(rows.map(row=>[row.path,r367.get(row.path)]));
const reader=(source:Map<string,string|undefined>)=>(path:string)=>source.get(path);
test("complete preinstall, installed R366 and installed R367 yield exact successor source",async()=>{
 expect(await readR367ReleaseSource(reader(pre))).toEqual(r367);expect(await readR367ReleaseSource(reader(after366))).toEqual(r367);expect(await readR367ReleaseSource(reader(installed))).toEqual(r367);
});
test("partial helpers, changed postimages and each retained retirement are refused",async()=>{
 const app=rows.find(row=>row.file.endsWith("/app.ts"))!,helper=rows.find(row=>row.file.endsWith("/ifc-worker-liveness.ts"))!,retired=rows.filter(row=>row.after===null);
 const partial=new Map(after366);partial.set(helper.path,r367.get(helper.path));await expect(readR367ReleaseSource(reader(partial))).rejects.toThrow("partial or changed");
 const bad=new Map(installed);bad.set(app.path,r367.get(app.path)+"\n");await expect(readR367ReleaseSource(reader(bad))).rejects.toThrow();
 for(const row of retired){const leftover=new Map(installed);leftover.set(row.path,pre.get(row.path));await expect(readR367ReleaseSource(reader(leftover))).rejects.toThrow()}
});
