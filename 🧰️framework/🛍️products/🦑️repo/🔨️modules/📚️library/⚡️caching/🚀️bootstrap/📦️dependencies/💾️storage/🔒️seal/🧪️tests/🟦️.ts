import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readdirSync,renameSync,rmSync,symlinkSync,unlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sealJavascriptDependencyGenerationV1,unsealJavascriptDependencyGenerationV1} from "../🟦️.ts";

const posix=process.platform!=="win32"&&process.getuid?.()!==0;
const oracle=(generation:string)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️links.py"),generation],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as Record<string,string>;};
const published=()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-seal-")),generation=join(directory,"gen");
 mkdirSync(join(generation,"node_modules/@semio-tech"),{recursive:true});mkdirSync(join(generation,"w/0"),{recursive:true});
 symlinkSync("/live/pkg",join(generation,"node_modules/@semio-tech/pkg"),"junction");symlinkSync("/live/third",join(generation,"node_modules/third"),"junction");
 return {directory,generation};
};

test.skipIf(!posix)("a sealed generation refuses every later bind, relink and rename, and its link set stays what the Python oracle read",()=>{
 const {directory,generation}=published();
 try{
  const before=oracle(generation);
  sealJavascriptDependencyGenerationV1(generation);
  expect(()=>{unlinkSync(join(generation,"node_modules/@semio-tech/pkg"));symlinkSync("/foreign/overlay",join(generation,"node_modules/@semio-tech/pkg"),"junction");}).toThrow(/EACCES|permission/iu);
  expect(()=>symlinkSync("/foreign/overlay",join(generation,"node_modules/added"),"junction")).toThrow(/EACCES|permission/iu);
  expect(()=>renameSync(join(generation,"node_modules/third"),join(generation,"node_modules/third.old"))).toThrow(/EACCES|permission/iu);
  expect(()=>symlinkSync("/x",join(generation,"bindings.json"))).toThrow(/EACCES|permission/iu);
  expect(oracle(generation)).toEqual(before);
  mkdirSync(join(generation,"w/0/inner"));
 }finally{unsealJavascriptDependencyGenerationV1(generation);rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(!posix)("unsealing makes the generation writable again for its owner and sealing twice changes nothing",()=>{
 const {directory,generation}=published();
 try{
  sealJavascriptDependencyGenerationV1(generation);sealJavascriptDependencyGenerationV1(generation);
  unsealJavascriptDependencyGenerationV1(generation);
  unlinkSync(join(generation,"node_modules/@semio-tech/pkg"));symlinkSync("/live/pkg2",join(generation,"node_modules/@semio-tech/pkg"),"junction");
  expect(oracle(generation)["node_modules/@semio-tech/pkg"]).toBe("/live/pkg2");
  expect(readdirSync(join(generation,"node_modules"))).toContain("third");
 }finally{unsealJavascriptDependencyGenerationV1(generation);rmSync(directory,{recursive:true,force:true});}
});
