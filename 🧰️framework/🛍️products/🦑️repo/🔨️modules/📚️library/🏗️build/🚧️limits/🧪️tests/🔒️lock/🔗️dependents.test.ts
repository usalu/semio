import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {cpSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "../🧫️fixtures/lock-dependents.json" with {type:"json"};
import {lockHoldersV1,lockIntroducedV1} from "../../🔒️lock/🟦️.ts";

const cargo=(directory:string)=>{const run=spawnSync("cargo",["update","--workspace","--offline","--manifest-path",join(directory,fixture.locked,"Cargo.toml")],{encoding:"utf8",cwd:directory});expect(run.status,run.stderr).toBe(0);return readFileSync(join(directory,fixture.locked,"Cargo.lock"),"utf8");};

for(const row of fixture.cases as readonly {name:string;append?:string;replace?:string;introduced:string[][];cargoChanges:boolean}[])test(`${row.name}: the check finds it in the dependent workspace exactly when cargo rewrites that lock`,()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-lock-dependents-")),before=join(root,"before"),after=join(root,"after");
 try{
  for(const[file,text]of Object.entries(fixture.files)){const path=join(before,file);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);mkdirSync(join(dirname(path),"src"),{recursive:true});writeFileSync(join(dirname(path),"src","lib.rs"),"");}
  const locked=cargo(before);
  cpSync(before,after,{recursive:true});
  const manifest=join(after,"shared","Cargo.toml"),text=readFileSync(manifest,"utf8");
  writeFileSync(manifest,row.replace===undefined?text+row.append:text.replace(row.replace,""));
  const holders=lockHoldersV1(before);
  expect(holders).toEqual([fixture.locked]);
  expect(lockIntroducedV1(before,after,["shared/Cargo.toml"],{holders}).map(one=>[one.code,one.item])).toEqual(row.introduced);
  expect(cargo(after)!==locked).toBe(row.cargoChanges);
  expect(lockIntroducedV1(after,after,["shared/Cargo.toml"],{holders})).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);
