import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,readlinkSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "./launcher-seed.json" with {type:"json"};

/** 🚀️ Step 3 of provisioning on every launcher/command state: a missing launcher is always built, so macOS services never run the native dispatcher through a foreign path. */
const directory=resolve(import.meta.dirname,".."),script=readFileSync(join(directory,readdirSync(directory).find(name=>name.endsWith(".sh"))!),"utf8");
const block=script.slice(script.indexOf('say "step 3'),script.indexOf("\nFACTS="));
const oracle=spawnSync(testPythonV1(),[join(import.meta.dirname,"launcher-seed.py")],{input:JSON.stringify(cases),encoding:"utf8"}).stdout.trim().split("\n").map(line=>JSON.parse(line));

test.each(cases.map((row,index)=>[row.name,row,oracle[index]] as const))("launcher seed: %s",(_name,row,expected)=>{
 const root=mkdtempSync(join(tmpdir(),"launcher-seed-"));
 try{
  const launcher=join(root,"launcher"),home=join(root,"home"),pub=join(root,"public"),built=join(root,"built");
  mkdirSync(launcher,{recursive:true});mkdirSync(join(home,".local/bin"),{recursive:true});
  if(row.launcher)writeFileSync(join(launcher,"repo"),"#!/bin/sh\n",{mode:0o755});
  if(row.command)writeFileSync(join(home,".local/bin/repo"),"#!/bin/sh\n",{mode:0o755});
  writeFileSync(join(root,"bootstrap.sh"),`touch "${built}"; printf '#!/bin/sh\\n' > "$2/repo"; chmod +x "$2/repo"\n`);
  const prelude=`say(){ :; }; fail(){ echo "$*" >&2; exit 9; }; run_as(){ "$@"; }\nLAUNCHER_BIN='${launcher}' WORKER_HOME='${home}' WORKER_USER=u WORKTREE='${root}' NATIVE_BOOTSTRAP=bootstrap.sh PLATFORM=${row.platform}\n`;
  chmodSync(join(root,"bootstrap.sh"),0o755);
  const run=spawnSync("bash",["-c",prelude+block.replaceAll("/usr/local/bin",pub)],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect({name:row.name,built:spawnSync("test",["-e",built]).status===0,linked:row.command?false:readlinkSync(join(home,".local/bin/repo"))===join(launcher,"repo"),
   public:readlinkSync(join(pub,"repo"))===join(launcher,"repo")?"launcher":"command"}).toEqual(expected);
 }finally{rmSync(root,{recursive:true,force:true});}
});
