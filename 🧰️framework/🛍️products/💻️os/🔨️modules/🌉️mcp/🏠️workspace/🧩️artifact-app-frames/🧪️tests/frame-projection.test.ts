import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import law from "./frame-projection.json" with {type:"json"};
test("frame projection has a separate owner and preserves its facade",async()=>{
 const base=resolve(import.meta.dir,"..");
 const source=await readFile(resolve(base,"🔎️projection/🦀️.rs"),"utf8");
 const facade=await readFile(resolve(base,"🦀️.rs"),"utf8");
 const manifest=await readFile(resolve(base,"🔎️projection/📦️packages/🦀️rust/Cargo.toml"),"utf8");
 expect(manifest).toContain('name = "'+law.name+'"');
 for(const name of [...law.public,...law.internal]){
  expect(source).toMatch(new RegExp("pub fn "+name+"(?:<[^>]+>)?\\("));
  expect(facade).toContain(name);
  expect(facade).not.toContain("fn "+name+"(");
 }
});
