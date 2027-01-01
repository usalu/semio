/** 🧪 Verifies controlled relocations and combined editor entry points. */
import {expect,test} from "bun:test";
import {dirname,resolve,sep} from "node:path";
import {integratedIfcPreview} from "./ifc-r378-integrated-preview.ts";

test("integrated IFC source keeps runtime inputs in the ordinary editor tree",async()=>{
 const {updates,plan}=await integratedIfcPreview();
 const root=process.cwd()+sep;
 expect(updates.size).toBe(19);
 expect(plan).toHaveLength(10);
 expect(plan.filter(item=>item.before===null)).toHaveLength(6);
 for(const [file,source] of updates){
  expect(file.startsWith(root)).toBe(true);
  expect(file).not.toContain("🎫️tickets");
  for(const [,specifier] of source.matchAll(/^import .*? from "(\.[^"]+)";/gmu)){
   const dependency=resolve(dirname(file),specifier);
   expect(dependency.startsWith(root)).toBe(true);
   expect(dependency).not.toContain("🎫️tickets");
   expect(updates.has(dependency)||Bun.file(dependency).size>0||Bun.file(dependency+".ts").size>0).toBe(true);
  }
 }
 const files=Array.from(updates);
 const app=files.find(([file])=>file.endsWith("/app.ts"))?.[1];
 expect(app).toContain("certified-type-solid");
 expect(app).toContain("authored-solid-world");
 expect(files.some(([file,source])=>file.includes("viewport")&&source.includes("tile"))).toBe(true);
});
