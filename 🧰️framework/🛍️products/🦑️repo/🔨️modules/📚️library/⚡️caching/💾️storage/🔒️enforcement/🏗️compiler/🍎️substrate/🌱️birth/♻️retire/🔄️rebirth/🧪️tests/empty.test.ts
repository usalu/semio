import {expect, test} from "bun:test";
import {existsSync, lstatSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./empty.json";
import {removeUnknownEmptyDirectoriesV1} from "../🧹️empty.ts";

test("only unknown empty directory trees are removed under the guard", () => {
 const root=mkdtempSync(join(tmpdir(),"rebirth-empty-"));
 try {
  for(const name of fixture.directories) mkdirSync(join(root,name),{recursive:true});
  for(const name of fixture.files) writeFileSync(join(root,name),"data");
  const outside=join(root,"known/empty"); symlinkSync(outside,join(root,"link"),"dir");
  let guards=0; removeUnknownEmptyDirectoriesV1(root,new Set(fixture.known),()=>{guards++});
  for(const name of fixture.remaining) expect(existsSync(join(root,name))).toBe(true);
  expect(existsSync(join(root,"unknown"))).toBe(false); expect(existsSync(join(root,"occupied/empty"))).toBe(false);
  expect(lstatSync(join(root,"link")).isSymbolicLink()).toBe(true); expect(guards).toBe(4);
 } finally {rmSync(root,{recursive:true,force:true});}
});
test("a failed guard prevents the pending removal",()=>{
 const root=mkdtempSync(join(tmpdir(),"rebirth-guard-"));
 try {mkdirSync(join(root,"empty")); expect(()=>removeUnknownEmptyDirectoriesV1(root,new Set(),()=>{throw Error("held")})).toThrow("held"); expect(existsSync(join(root,"empty"))).toBe(true);} finally {rmSync(root,{recursive:true,force:true});}
});
