/** 🧪️ Laws of the service home: the language-neutral cases, the account's home against Python's `pwd`, and a process with a redirected `HOME` that never reaches an invented `launchctl`, under Bun and Node. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {accountHomeV1,foreignServiceRefusalV1} from "../🟨️.mjs";

test("a command that changes a service is refused exactly when the home is not the account's",()=>{
 for(const row of fixture.cases){
  const refusal=foreignServiceRefusalV1(row.command,row.args,row.home,{account:fixture.account,path:""});
  expect(refusal!==undefined,JSON.stringify(row)).toBe(row.refused);
  if(refusal!==undefined){expect(refusal).toContain("Refused:");expect(refusal).toContain("Abgelehnt:");}
 }
});

test.skipIf(process.platform==="win32")("a redirected HOME never reaches the service manager, the account's home does, under every runtime",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"service-home-"))),bin=join(root,"bin"),log=join(root,"calls"),node=Bun.which("node");
 try{
  const account=spawnSync("python3",["-I","-c","import os,pwd;print(pwd.getpwuid(os.getuid()).pw_dir)"],{encoding:"utf8"}).stdout.trim();
  expect(accountHomeV1()).toBe(account);
  mkdirSync(bin);writeFileSync(join(bin,"launchctl"),`#!/bin/sh\necho "$*" >> '${log}'\n`);chmodSync(join(bin,"launchctl"),0o755);
  for(const runtime of [process.execPath,...node?[node]:[]])for(const command of ["launchctl",join(bin,"launchctl")])for(const home of [root,account]){
   rmSync(log,{force:true});
   const run=spawnSync(runtime,[join(import.meta.dir,"🔬️probe.mjs"),command,"bootstrap","gui/501","invented.plist"],{encoding:"utf8",env:{HOME:home,PATH:bin+":/usr/bin:/bin"}});
   expect(run.status,run.stderr).toBe(0);
   expect([JSON.parse(run.stdout).refused!==null,existsSync(log)],runtime+" "+command+" "+home).toEqual(home===root?[true,false]:[false,true]);
   if(home===account)expect(readFileSync(log,"utf8")).toBe("bootstrap gui/501 invented.plist\n");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("an account nobody can name refuses every change in both languages and still lets a service be read",()=>{
 for(const row of fixture.cases){
  const refusal=foreignServiceRefusalV1(row.command,row.args,fixture.account,{account:undefined,path:""}),changes=fixture.cases.some(other=>other.refused&&other.command===row.command&&other.args.join(" ")===row.args.join(" "));
  expect(refusal!==undefined,JSON.stringify(row)).toBe(changes);
  if(refusal!==undefined){expect(refusal).toContain("could not be asked");expect(refusal).toContain("ließ sich nicht erfragen");}
 }
});

test("a stand-in below the temporary folder may run with a redirected home",()=>{
 const root=mkdtempSync(join(tmpdir(),"service-home-"));
 try{
  writeFileSync(join(root,"launchctl"),"");
  const ask=(path:string)=>foreignServiceRefusalV1("launchctl",["kickstart","x"],root,{account:fixture.account,path});
  expect(ask(root)).toBeUndefined();
  expect(ask("/semio-no-such-folder")).toBeDefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
