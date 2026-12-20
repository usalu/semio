import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {parse} from "@iarna/toml";
import fixture from "./standalone-root.json" with {type:"json"};

test("standalone serve root binds its declared owners and their public functions",()=>{
 const base=resolve(import.meta.dir,"../⌨️command"),manifest=resolve(base,"📦️packages/🦀️rust/Cargo.toml"),source=readFileSync(resolve(base,"🦀️.rs"),"utf8"),document=parse(readFileSync(manifest,"utf8")) as any;
 expect(resolve(dirname(manifest),document.lib.path)).toBe(resolve(base,"🦀️.rs"));
 expect(source).not.toMatch(/^use super::/mu);
 for(const row of fixture){
  const dependency=document.dependencies[row.package];expect(dependency,row.package).toBeDefined();
  const root=resolve(dirname(manifest),dependency.path),owner=parse(readFileSync(resolve(root,"Cargo.toml"),"utf8")) as any;expect(owner.package.name).toBe(row.package);
  const ownerSource=readFileSync(resolve(root,owner.lib.path),"utf8");
  expect(source).toContain("use "+row.package.replaceAll("-","_")+" as "+row.alias+";");
  for(const name of row.symbols)expect(new RegExp("\\bpub (?:fn|use) [^\\n]*\\b"+name+"\\b","u").test(ownerSource),name).toBe(true);
 }
});
