/** 🧪 Verifies complete R366 source admission and retirement fencing. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {readR366ReleaseSource} from "./ifc-r366-release-source";
import {updates} from "./ifc-standalone-r366-portable";
import {updates as r361} from "./ifc-standalone-r361-portable";
import plan from "./ifc-r366-source-plan.json";
const rows=plan.files.map(row=>({...row,path:resolve(row.file)}));
const actual=(path:string)=>{try{return readFileSync(path,"utf8")}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
const pre=new Map(rows.map(row=>[row.path,actual(row.path)]));
const installed=new Map<string,string|undefined>(rows.map(row=>[row.path,updates.get(row.path)]));
const reader=(source:Map<string,string|undefined>)=>(path:string)=>source.get(path);
test("complete preinstall and installed sources produce identical fourteen R366 postimages",async()=>{
 expect(await readR366ReleaseSource(reader(pre))).toEqual(updates);expect(await readR366ReleaseSource(reader(installed))).toEqual(updates);const app=rows.find(row=>row.file.endsWith("/app.ts"))!,landed=new Map(pre);landed.set(app.path,r361.get(app.path));expect(await readR366ReleaseSource(reader(landed))).toEqual(updates);
});
test("partial installation, missing companion and surviving retired source are refused",async()=>{
 const app=rows.find(row=>row.file.endsWith("/app.ts"))!,companion=rows.find(row=>row.file.endsWith("/owned-bucket.ts"))!,retired=rows.filter(row=>row.after===null);
 const partial=new Map(pre);partial.set(app.path,updates.get(app.path));await expect(readR366ReleaseSource(reader(partial))).rejects.toThrow("partial or changed");
 const missing=new Map(installed);missing.delete(companion.path);await expect(readR366ReleaseSource(reader(missing))).rejects.toThrow("partial or changed");
 for(const row of retired){const leftover=new Map(installed);leftover.set(row.path,pre.get(row.path));await expect(readR366ReleaseSource(reader(leftover))).rejects.toThrow("partial or changed")}
 const changed=new Map(installed);changed.set(companion.path,updates.get(companion.path)+"\n");await expect(readR366ReleaseSource(reader(changed))).rejects.toThrow("partial or changed");
});
