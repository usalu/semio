import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🔣️two-roots.json" with {type:"json"};
import {cloneNodeModulesV1,repointWorkspaceLinksV1} from "../🟦️.ts";

/** 🧪 Two roots with one lockfile: the clone gets its own links, the source root and its store keep theirs. */
test("two roots get correct non-crossing workspace links",()=>{
 const base=mkdtempSync(join(tmpdir(),"nm-")),source=join(base,"a"),clone=join(base,"b"),store=join(base,"store","node_modules");
 try{
  mkdirSync(join(store,fixture.scopes[0]!),{recursive:true});mkdirSync(join(store,fixture.thirdParty[0]!),{recursive:true});writeFileSync(join(store,fixture.thirdParty[0]!,"index.js"),"x");
  for(const name of fixture.packages){mkdirSync(join(source,"pkgs",name),{recursive:true});symlinkSync(join(source,"pkgs",name),join(store,fixture.scopes[0]!,name));}
  symlinkSync(store,join(source,"node_modules"));mkdirSync(join(clone,"pkgs"),{recursive:true});
  const before=fixture.packages.map(name=>readlinkSync(join(store,fixture.scopes[0]!,name)));
  expect(cloneNodeModulesV1(source,clone)).toBe(fixture.packages.length);
  fixture.packages.forEach((name,index)=>{expect(readlinkSync(join(store,fixture.scopes[0]!,name))).toBe(before[index]!);expect(readlinkSync(join(clone,"node_modules",fixture.scopes[0]!,name))).toBe(join(clone,"pkgs",name));});
  expect(lstatSync(join(clone,"node_modules")).isSymbolicLink()).toBe(false);
  expect(readFileSync(join(clone,"node_modules",fixture.thirdParty[0]!,"index.js"),"utf8")).toBe("x");
  expect(()=>repointWorkspaceLinksV1(join(source,"node_modules"),source,clone)).toThrow("repoint.node-modules.symlink");
  fixture.packages.forEach((name,index)=>expect(readlinkSync(join(store,fixture.scopes[0]!,name))).toBe(before[index]!));
 }finally{rmSync(base,{recursive:true,force:true});}
});
