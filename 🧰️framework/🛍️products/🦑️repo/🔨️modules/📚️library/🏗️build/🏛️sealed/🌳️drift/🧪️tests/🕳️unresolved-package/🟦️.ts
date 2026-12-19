import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {lstatSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import vectors from "./unresolved-package.json";
import {readSealedReceiptV1,sealedEntryOfV1,sealedHashV1,sealedTreeDriftV1,sealedTreeOfCaptureV1,sealedUnresolvedPackagePathsV1} from "../../../🟦️.ts";
import {rebuildSealedReceiptV1} from "../../../📤️promotion/🟦️.ts";

test("a capture that found a package absent drifts once an installation provides it",()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-absent-package-"));
 try{
  mkdirSync(join(root,"tool"),{recursive:true});
  const environment={SEMIO_PACKAGE_MANAGER_JAVASCRIPT:"bun"},rootStat=lstatSync(root,{bigint:true});
  const tree=sealedTreeOfCaptureV1(root,[],{directories:[{path:"",dev:String(rootStat.dev),ino:String(rootStat.ino)}],observations:[{kind:"package",specifier:"playwright/test",from:"tool",candidate:null}]})!;
  expect(tree.absent.filter(path=>path.endsWith("playwright"))).toEqual(["tool/node_modules/playwright","node_modules/playwright"]);
  expect(sealedTreeDriftV1(root,tree,undefined,environment)).toEqual({fresh:true,changed:[]});
  mkdirSync(join(root,"node_modules","playwright"),{recursive:true});writeFileSync(join(root,"node_modules","playwright","package.json"),"{}");
  expect(sealedTreeDriftV1(root,tree,undefined,environment)).toEqual({fresh:false,changed:["node_modules/playwright"]});
  expect(sealedUnresolvedPackagePathsV1("@scope/name/sub","")).toEqual(["node_modules/@scope/name"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a capture that found a package absent drifts when a partial installation appears and settles on its listing",()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-partial-package-"));
 try{
  const environment={SEMIO_PACKAGE_MANAGER_JAVASCRIPT:"bun"},rootStat=lstatSync(root,{bigint:true}),structure=()=>({directories:[{path:"",dev:String(rootStat.dev),ino:String(rootStat.ino)}],observations:[{kind:"package" as const,specifier:"typescript",from:".",candidate:null}]});
  const before=sealedTreeOfCaptureV1(root,[],structure())!;
  expect(before.absent).toContain("node_modules/typescript");
  mkdirSync(join(root,"node_modules","typescript"),{recursive:true});
  expect(sealedTreeDriftV1(root,before,undefined,environment).changed).toEqual(["node_modules/typescript"]);
  const partial=sealedTreeOfCaptureV1(root,[],structure())!;
  expect(partial.absent).not.toContain("node_modules/typescript");expect(partial.listings.map(row=>row[0])).toEqual(["node_modules/typescript"]);
  expect(sealedTreeDriftV1(root,partial,undefined,environment)).toEqual({fresh:true,changed:[]});
  writeFileSync(join(root,"node_modules","typescript","package.json"),"{}");
  expect(sealedTreeDriftV1(root,partial,undefined,environment).changed).toEqual(["node_modules/typescript"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the unresolved package paths agree with the Python oracle and with Node's module lookup",()=>{
 const python=testPythonV1();if(!python)throw Error("Python required");
 const run=Bun.spawnSync([python,"-I",resolve(import.meta.dir,"unresolved-package.py"),resolve(import.meta.dir,"unresolved-package.json")],{stdout:"pipe",stderr:"pipe"});
 expect(run.stderr.toString()).toBe("");
 const expected=vectors.map(row=>row.paths);
 expect(JSON.parse(run.stdout.toString())).toEqual(expected);
 expect(vectors.map(row=>[...sealedUnresolvedPackagePathsV1(row.specifier,row.from)])).toEqual(expected);
 const root=resolve("/semio-lookup");
 for(const row of vectors){
  const name=row.specifier.split("/").slice(0,row.specifier.startsWith("@")?2:1).join("/"),node=(createRequire(join(root,row.from,"x.js")).resolve.paths(name)??[]).filter(path=>path.startsWith(root+"/")||path===join(root,"node_modules")).map(path=>join(path,name).slice(root.length+1));
  expect(node,row.id).toEqual(expected[vectors.indexOf(row)]);
 }
});

test("a scoped workspace package imported by a deep JSON subpath drifts when its symlink appears, and a tree born after the capture began stays stale",()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-symlink-package-"));
 try{
  mkdirSync(join(root,"a"),{recursive:true});mkdirSync(join(root,"target"),{recursive:true});
  const environment={SEMIO_PACKAGE_MANAGER_JAVASCRIPT:"bun"},rootStat=lstatSync(root,{bigint:true}),specifier="@semio-tech/process/artifacts/publication/sources/schema.json";
  const structure={directories:[{path:"",dev:String(rootStat.dev),ino:String(rootStat.ino)}],observations:[{kind:"package" as const,specifier,from:"a",candidate:null}]};
  const tree=sealedTreeOfCaptureV1(root,[],structure)!;
  expect(tree.absent).toEqual(expect.arrayContaining(["a/node_modules/@semio-tech/process","node_modules/@semio-tech/process"]));
  expect(sealedTreeDriftV1(root,tree,undefined,environment).fresh).toBe(true);
  mkdirSync(join(root,"node_modules","@semio-tech"),{recursive:true});symlinkSync(join(root,"target"),join(root,"node_modules","@semio-tech","process"),"dir");
  expect(sealedTreeDriftV1(root,tree,undefined,environment).changed).toEqual(["node_modules/@semio-tech/process"]);
  const born=sealedTreeOfCaptureV1(root,[],structure,undefined,environment,undefined,Date.now()-60_000)!;
  expect(born.absent).toContain("node_modules/@semio-tech/process");
  expect(sealedTreeDriftV1(root,born,undefined,environment).fresh).toBe(false);
  const older=sealedTreeOfCaptureV1(root,[],structure,undefined,environment,undefined,Date.now()+60_000)!;
  expect(older.absent).not.toContain("node_modules/@semio-tech/process");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a receipt of the version before the unresolved package facts is not readable, and a rebuilt receipt claims the absent packages of its snapshot",()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-receipt-version-"));
 try{
  const entry=sealedEntryOfV1(root,"tool/entry.ts"),text=JSON.stringify({version:1,root,entry:"tool/entry.ts",files:[{path:"tool/entry.ts",sha256:"a".repeat(64),base64:"",imports:{"@semio-tech/process/x.json":"installed:@semio-tech/process@absent","fs":"node:fs"}}]}),digest=sealedHashV1(text),loader="loader";
  const loaderHash=sealedHashV1(loader),pointer={version:1 as const,entry:entry.entry,digest,loader:loaderHash,bytes:text.length,files:1,promotedAtMs:1,previous:[]};
  mkdirSync(dirname(entry.snapshot(digest)),{recursive:true});writeFileSync(entry.snapshot(digest),text);writeFileSync(entry.loader(loaderHash),loader);
  const old={version:1,entry:entry.entry,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:{files:[],directories:[],listings:[],absent:[]}};
  writeFileSync(entry.receipt(digest),JSON.stringify(old));
  expect(readSealedReceiptV1(entry,digest)).toBeUndefined();
  expect(rebuildSealedReceiptV1(entry,pointer,2)).toBe(true);
  const rebuilt=readSealedReceiptV1(entry,digest)!;
  expect(rebuilt.version).toBe(2);
  expect(rebuilt.tree!.absent).toEqual(["tool/node_modules/@semio-tech/process","node_modules/@semio-tech/process"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
