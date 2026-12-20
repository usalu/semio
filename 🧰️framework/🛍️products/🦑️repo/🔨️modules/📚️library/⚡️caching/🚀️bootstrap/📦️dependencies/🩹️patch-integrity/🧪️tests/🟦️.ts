import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import {javascriptDependencyPatchFlawV1,javascriptDependencyPatchInputFilesV1,javascriptDependencyPatchInstallFaultV1,javascriptDependencyPatchTextsV1} from "../🟦️.ts";

test("hunk header counts agree with git apply on every vector",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-patch-"));
 try{for(const row of vectors){
  const path=join(directory,"p.patch");writeFileSync(path,row.patch);
  const oracle=spawnSync("git",["apply","--numstat",path],{encoding:"utf8"});
  expect(oracle.status===0,row.id).toBe(row.valid);
  expect(javascriptDependencyPatchFlawV1(Buffer.from(row.patch))===undefined,row.id).toBe(row.valid);
 }}finally{rmSync(directory,{recursive:true,force:true});}
});

test("the flaw names the header line and both counts",()=>{
 const flaw=javascriptDependencyPatchFlawV1(Buffer.from(vectors.find(row=>row.id==="truncated-at-end")!.patch))!;
 expect(flaw.line).toBe(4);expect(flaw.expected).toEqual({old:4,new:4});expect(flaw.found).toEqual({old:2,new:2});
});

test("the committed patches of the repository are intact",()=>{
 const root=join(import.meta.dir,"..","..","..","..","🩹️patches");
 for(const name of ["next@15.5.28.patch","nx@23.2.0.patch"]){
  const path=join(root,name),oracle=spawnSync("git",["apply","--numstat",path],{encoding:"utf8"});
  expect(oracle.status,name).toBe(0);
  expect(javascriptDependencyPatchFlawV1(readFileSync(path)),name).toBeUndefined();
 }
});

const checkout=(patch:string|undefined):string=>{
 const root=mkdtempSync(join(tmpdir(),"semio-patch-root-"));
 writeFileSync(join(root,"package.json"),JSON.stringify({name:"r",patchedDependencies:{"x@1.0.0":"patches/x@1.0.0.patch"}}));
 writeFileSync(join(root,"bun.lock"),'{"lockfileVersion":1,"workspaces":{"":{"name":"r"}},"packages":{}}');
 if(patch!==undefined){mkdirSync(join(root,"patches"));writeFileSync(join(root,"patches","x@1.0.0.patch"),patch);}
 return root;
};

test("a declared patch that is truncated or missing is refused offline in each language and an intact one is not",()=>{
 const intact=vectors.find(row=>row.valid)!.patch,broken=vectors.find(row=>row.id==="truncated-at-end")!.patch,good=checkout(intact),bad=checkout(broken),absent=checkout(undefined);
 try{
  expect(javascriptDependencyPatchTextsV1(good)).toEqual([]);
  const [english]=javascriptDependencyPatchTextsV1(bad,["en"]),[german]=javascriptDependencyPatchTextsV1(bad,["de"]),[both]=javascriptDependencyPatchTextsV1(bad);
  expect(english).toContain("patches/x@1.0.0.patch");expect(english).toContain("announces 4 old and 4 new lines but holds 2 and 2");
  expect(german).toContain("kündigt 4 alte und 4 neue Zeilen an");expect(both).toBe(english+"\n"+german);
  expect(javascriptDependencyPatchTextsV1(absent,["en"])[0]).toContain("does not exist");
  expect(spawnSync("git",["apply","--numstat",join(bad,"patches","x@1.0.0.patch")],{encoding:"utf8"}).status).not.toBe(0);
  expect(javascriptDependencyPatchInputFilesV1(good)).toEqual(["patches/x@1.0.0.patch"]);
 }finally{for(const root of[good,bad,absent])rmSync(root,{recursive:true,force:true});}
});

test("repo preflight and the land gates and rechecks read the patch check",()=>{
 const build=join(import.meta.dir,"..","..","..","..","..","🏗️build"),read=(...parts:string[])=>readFileSync(join(build,...parts,"🟦️.ts"),"utf8");
 for(const source of[read("🩺️preflight"),read("🚉️land","🔬️gates")])expect(source).toContain("javascriptDependencyPatchTextsV1");
 expect(read("🚉️land","🔁️recheck")).toContain("javascriptDependencyPatchInputFilesV1");
});

test("the installer's refusal of a well formed patch is typed by its staged path and content digest",()=>{
 const bytes=Buffer.from("diff --git a/f b/f\n"),files=[{path:"/store/g/patches/0.patch",bytes:Buffer.from("x")},{path:"/store/g/patches/1.patch",bytes}];
 const fault=javascriptDependencyPatchInstallFaultV1("Resolving dependencies\nerror: failed to parse patchfile: [token]\nerror: failed to apply patchfile (patches/1.patch)\n",files)!;
 expect(fault.patch).toBe("patches/1.patch");expect(fault.sha256).toBe(createHash("sha256").update(bytes).digest("hex"));expect(fault.reason).toContain("failed to parse patchfile");
 expect(javascriptDependencyPatchInstallFaultV1("error: lockfile had changes, but lockfile is frozen",files)).toBeUndefined();
 const texts=JSON.parse(readFileSync(join(import.meta.dir,"..","..","..","..","📖️texts","🔣️.json"),"utf8"));
 for(const language of["en","de"])expect(texts.messages["bootstrap.dependency-patch-rejected"][language]).toContain("{sha256}");
});

test("a flawed patch is refused before any generation key exists, so no generation is ever captured from it",()=>{
 const source=readFileSync(join(import.meta.dir,"..","..","💾️storage","🟦️.ts"),"utf8");
 expect(source.indexOf("bootstrap.dependency-patch-invalid")).toBeLessThan(source.indexOf("const generation=javascriptDependencyContentKeyV1"));
 expect(source).toContain('"bootstrap.dependency-patch-rejected"');
});
