import {createHash} from "node:crypto";
import {mkdtempSync, mkdirSync, realpathSync, rmSync, symlinkSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {acquireDependencyEnsureTurnV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/📦️dependency-turn/🟦️.ts";
import {machinePathV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/📦️dependency-turn/🧪️tests/🔣️.json" with {type:"json"};
const scratch=mkdtempSync(join(import.meta.dir,"🗑️generated","dt-")),root=join(scratch,"r"),alias=join(scratch,"a");
mkdirSync(root);
symlinkSync(root,alias,"junction");
let release:(()=>void)|undefined;
let following:Promise<(()=>void)|undefined>|undefined;
try{
 if(await acquireDependencyEnsureTurnV1(root,fixture.unrelated))throw Error("Unrelated commands joined the ensure turn");
 release=await acquireDependencyEnsureTurnV1(root,fixture.command);
 if(!release)throw Error("No ensure turn");
 const canonical=realpathSync(root),resource="dependencies-ensure:"+canonical;
 const name=createHash("sha256").update(resource).digest("hex")+".sqlite",database=machinePathV1(canonical,".cache","f","provision-leases",name);
 const oracle=(expected:string)=>{
  const probe=spawnSync("/usr/bin/python3",["-I","-c","import sqlite3,sys\nc=sqlite3.connect(sys.argv[1],timeout=0)\ntry:\n c.execute('BEGIN EXCLUSIVE')\nexcept sqlite3.OperationalError as error:\n print('held' if str(error)=='database is locked' else error)\nelse:\n print('free')\n c.rollback()",database],{encoding:"utf8"});
  if(probe.status!==0||probe.stdout.trim()!==expected)throw Error(JSON.stringify(probe));
 };
 oracle(fixture.aliasBlocked?"held":"free");
 let reached=false;
 following=acquireDependencyEnsureTurnV1(alias,fixture.command).then(turn=>{reached=true;return turn;});
 await new Promise(resolve=>setTimeout(resolve,35));
 if(reached===fixture.aliasBlocked)throw Error("Alias was not serialized");
 release();
 release=undefined;
 const next=await following;
 following=undefined;
 if(Boolean(next)!==fixture.afterRelease)throw Error("The earlier owner did not release its turn");
 next?.();
 oracle("free");
 console.log(JSON.stringify({canonicalAliasSerialized:true,independentLockObserved:true,unrelatedCommandBypassed:true}));
}finally{
 release?.();
 (await following)?.();
 rmSync(scratch,{recursive:true,force:true});
}
