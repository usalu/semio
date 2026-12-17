import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import law from "./crate-boundary.json" with {type:"json"};

test("compiled components have one crate and retain their public facade",async()=>{
 const root=resolve(import.meta.dir,"../../../../../../../..");
 const path=resolve(import.meta.dir,"..");
 const manifest=await readFile(resolve(path,"📦️packages/🦀️rust/Cargo.toml"),"utf8");
 const facade=await readFile(resolve(path,"../../⚙️plugin-runtime/🦀️.rs"),"utf8");
 const consumer=await readFile(resolve(path,"../../⚙️plugin-runtime/📦️packages/🦀️rust/Cargo.toml"),"utf8");
 const source=await readFile(resolve(path,"🦀️.rs"),"utf8");
 expect(manifest).toContain(`name = "${law.name}"`);
 const packageManifest=Bun.TOML.parse(manifest) as {package:{workspace:string}};
 expect(resolve(path,"📦️packages/🦀️rust",packageManifest.package.workspace)).toBe(root);
 expect(facade).toContain(`pub use semio_os_mcp_compiled_components as ${law.module};`);
 expect(consumer).toContain(`${law.name}/${law.feature}`);
 expect(source).toContain('"workspace_quick::isolated_compile_worker_entry"');
 expect(source).toContain("pub(crate) struct CompileFlightState");
 expect(source).not.toContain("pub(super) struct CompileFlightState");
 expect(await readFile(resolve(root,"Cargo.toml"),"utf8")).toContain(law.rootMember);
 expect(await readFile(resolve(root,"🧰️framework/Cargo.toml"),"utf8")).toContain(law.frameworkMember);
 for(const name of ["Cargo.lock","🌎️hub/Cargo.lock"]){
  const lock=Bun.TOML.parse(await readFile(resolve(root,name),"utf8")) as {package:{name:string;dependencies?:string[]}[]};
  const extracted=lock.package.filter(item=>item.name===law.name),runtime=lock.package.find(item=>item.name==="semio-os-mcp-plugin-runtime");
  expect(extracted).toHaveLength(1);
  expect(runtime?.dependencies).toContain(law.name);
  for(const dependency of ["semio-framework-hash","semio-framework-async","semio-framework-async-sync","semio-framework-job","semio-framework-value","semio-os-mcp-catalog","semio-os-mcp-foundation","semio-os-mcp-port","semio-plugin-host"])expect(extracted[0]?.dependencies).toContain(dependency);
 }
});
