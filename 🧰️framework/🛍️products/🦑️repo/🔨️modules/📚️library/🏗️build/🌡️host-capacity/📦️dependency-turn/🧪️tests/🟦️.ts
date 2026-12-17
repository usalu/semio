import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync, mkdirSync, rmSync, symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {acquireDependencyEnsureTurnV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

test("the dependency turn protects actual host admission for canonical aliases", async()=>{
 const sandbox=mkdtempSync(join(tmpdir(),"dependency-turn-")),root=join(sandbox,"repo"),alias=join(sandbox,"alias");
 mkdirSync(root);
 symlinkSync(root,alias,"junction");
 let release:(()=>void)|undefined;
 let following:Promise<(()=>void)|undefined>|undefined;
 try{
  expect(await acquireDependencyEnsureTurnV1(root,fixture.unrelated)).toBeUndefined();
  release=await acquireDependencyEnsureTurnV1(root,fixture.command);
  const canonical=(await import("node:fs")).realpathSync(root),resource="dependencies-ensure:"+canonical;
  const name=createHash("sha256").update(resource).digest("hex")+".sqlite",database=machinePathV1(canonical,".cache","f","provision-leases",name);
  const oracle=(blocked:boolean)=>{
   const check=spawnSync("python3",["-I","-c","import sqlite3,sys\nc=sqlite3.connect(sys.argv[1],timeout=0)\ntry:\n c.execute('BEGIN EXCLUSIVE')\nexcept sqlite3.OperationalError as error:\n print('held' if str(error)=='database is locked' else error)\nelse:\n print('free')\n c.rollback()",database],{encoding:"utf8"});
   expect(check.status,check.stderr).toBe(0);
   expect(check.stdout.trim()).toBe(blocked?"held":"free");
  };
  oracle(fixture.aliasBlocked);
  let reached=false;
  following=acquireDependencyEnsureTurnV1(alias,fixture.command).then(turn=>{reached=true;return turn;});
  await new Promise(resolve=>setTimeout(resolve,25));
  expect(reached).toBe(!fixture.aliasBlocked);
  release?.();
  release=undefined;
  const next=await following;
  following=undefined;
  expect(Boolean(next)).toBe(fixture.afterRelease);
  next?.();
  oracle(false);
 }finally{
  release?.();
  (await following)?.();
  rmSync(sandbox,{recursive:true,force:true});
 }
});
