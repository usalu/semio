import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sealedTreeDriftV1,sealedTreeOfCaptureV1,sealedUnresolvedPackagePathsV1} from "../../../🟦️.ts";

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
