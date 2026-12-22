import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {machineDirectoryV1,readMachineSigningFingerprintV1} from "../🟨️.mjs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

test("machine public fingerprint accepts only a bounded physical version 2 state",()=>{
 const home=mkdtempSync(join(tmpdir(),"machine-pin-")),directory=machineDirectoryV1(home),file=join(directory,schema.definitions.Policy.const.machine.state),pin="a".repeat(40);
 const state={version:2,sha1:pin,subject:"fixture",keychain:"absent",notAfter:"fixture",createdAtMs:1};
 const read=()=>readMachineSigningFingerprintV1({home,platform:"darwin"});
 try{
  mkdirSync(directory,{recursive:true});
  expect(read()).toBeUndefined();
  const oracle=spawnSync("python3",["-I","-c",'import json,re,sys; v=json.load(sys.stdin); print(v["sha1"] if v["version"]==2 and re.fullmatch("[0-9a-f]{40}",v["sha1"]) else "")'],{input:JSON.stringify(state),encoding:"utf8"});
  expect(oracle.status).toBe(0);
  writeFileSync(file,JSON.stringify(state));expect(read()).toBe(oracle.stdout.trim());
  expect(readMachineSigningFingerprintV1({home,platform:"linux"})).toBeUndefined();
  rmSync(file);writeFileSync(join(directory,"target"),JSON.stringify(state));
  if(process.platform!=="win32"){symlinkSync(join(directory,"target"),file);expect(read()).toBeUndefined();rmSync(file);}
  writeFileSync(file,"{");expect(read()).toBeUndefined();
  writeFileSync(file," ".repeat(schema.definitions.Policy.const.machine.stateMaximumBytes+1));expect(read()).toBeUndefined();
  rmSync(file);mkdirSync(file);expect(read()).toBeUndefined();
 }finally{rmSync(home,{recursive:true,force:true});}
});
