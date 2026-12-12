import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync,statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname,join,parse,resolve } from "node:path";
import cases from "./uploader-host-cwd.json" with {type:"json"};
const {volumeMountOfV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts"));
const source="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts";
const before=readFileSync(source,"utf8");
const patch=readFileSync(new URL("./uploader-host-cwd.patch",import.meta.url),"utf8").split("\n");
const afterFunction=patch.filter(line=>line.startsWith("+export function uploaderSpawnOptionsV1")||line.startsWith("+ const mount=")||line.startsWith("+ return Object.freeze({cwd:")||line==="+}").map(line=>line.slice(1)).join("\n");
const original=before.split("\n").find(line=>line.startsWith("export function uploaderSpawnOptionsV1"));
const load=text=>new Function("homedir","dirname","volumeMountOfV1",new Bun.Transpiler({loader:"ts"}).transformSync(text.replace("export function","function"))+";return uploaderSpawnOptionsV1;")(homedir,dirname,volumeMountOfV1);
test("detached uploader working directory lives outside its spool mount",()=>{
 const options=load(afterFunction),formerly=load(original),base=parse(process.cwd()).root;
 using oracle=new Database(":memory:");
 const infer=oracle.query("select case when json_array_length(?1)=0 then null else json_remove(?1,'$[#-1]') end as parent");
 for(const row of cases){
  const root=join(base,...row.root),mount=join(base,...row.mount),env={A:"1"};
  const expected=row.parent===null?homedir():join(base,...row.parent);
  const candidate=options(root,env,()=>mount);
  const viaSql=infer.get(JSON.stringify(row.mount)).parent;
  expect(viaSql===null?null:JSON.parse(viaSql),row.case).toEqual(row.parent);
  expect(candidate,row.case).toEqual({cwd:expected,env,detached:true,stdio:"ignore",windowsHide:true});
  expect(formerly(root,env).cwd,row.case).toBe(root);
  expect(candidate.cwd,row.case).not.toBe(root);
 }
});
test("the recorded Rust mount and candidate cwd have different devices while mounted",()=>{
 const root=resolve(".cache/b/r/m/u");
 let store;
 try{store=statSync(root);}catch{return;}
 const mount=volumeMountOfV1(root);
 if(dirname(mount)===mount||!mount.endsWith(join(".cache","b","r","m")))return;
 const candidate=load(afterFunction)(root,{});
 expect(candidate.cwd).toBe(dirname(mount));
 expect(statSync(candidate.cwd).dev).not.toBe(store.dev);
});
