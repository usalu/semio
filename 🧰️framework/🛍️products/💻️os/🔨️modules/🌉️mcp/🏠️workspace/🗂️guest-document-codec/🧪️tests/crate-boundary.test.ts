import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {limitsMeasureCrateV1,limitsReadCrateV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import law from "./crate-boundary.json" with {type:"json"};

const root=resolve(import.meta.dir,"../../../../../../../..");

test(`${law.name} is a workspace crate of its own`,async()=>{
 const manifest=await readFile(resolve(root,law.manifests[0]!),"utf8");
 const parsed=Bun.TOML.parse(manifest) as {package:{name:string;workspace:string}};
 expect(parsed.package.name).toBe(law.name);
 expect(resolve(root,law.rootMember,parsed.package.workspace)).toBe(root);
 expect(await readFile(resolve(root,"Cargo.toml"),"utf8")).toContain(law.rootMember);
 expect(await readFile(resolve(root,"🧰️framework/Cargo.toml"),"utf8")).toContain(law.frameworkMember);
 const facade=await readFile(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/🦀️.rs"),"utf8");
 expect(facade).toContain(`pub use ${law.name.replaceAll("-","_")} as ${law.module};`);
 const lock=Bun.TOML.parse(await readFile(resolve(root,"Cargo.lock"),"utf8")) as {package:{name:string;dependencies?:string[]}[]};
 const extracted=lock.package.filter(item=>item.name===law.name),runtime=lock.package.find(item=>item.name==="semio-os-mcp-plugin-runtime");
 expect(extracted).toHaveLength(1);
 expect(runtime?.dependencies).toContain(law.name);
 for(const dependency of law.dependencies)expect(extracted[0]?.dependencies).toContain(dependency);
});

test(`${law.name} and the plugin runtime keep headroom under their source boundaries`,async()=>{
 for(const path of law.manifests){
  const crate=limitsReadCrateV1(root,path)!;
  const closure=(await limitsMeasureCrateV1(root,crate,{kinds:["lib","lib-test"],deferCompilerGenerated:false}))!;
  const share=(value:number,limit:number)=>Math.ceil(value*10000/limit);
  expect(share(closure.physical.bytes.value,crate.boundary.maxSourceBytes),`${crate.name} bytes`).toBeLessThan(law.maximumBasisPoints);
  expect(share(closure.physical.files.value,crate.boundary.maxSourceFiles),`${crate.name} files`).toBeLessThan(law.maximumBasisPoints);
  expect(share(closure.lines,crate.boundary.maxActiveLines),`${crate.name} lines`).toBeLessThan(law.maximumBasisPoints);
 }
});
