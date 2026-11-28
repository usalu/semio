import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,existsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {agentSessionLockErrorV1,agentSessionStoreV1,setAgentSessionCapabilityV1} from "../g94/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";

/** 🔐️ Contract: a session lock that stays held names its holder (pid, start, command, age) in both languages and ends at its bound; the lock of a dead holder (pid and start time no longer name a process) is reclaimed at once instead of after the stale time.
 * @see ../../🗄️store/🟦️.ts */
const scratch=mkdtempSync(join(tmpdir(),"as-lock-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

test("the expiry error names pid, start, command and age in English and German; an unnamed lock says so and names the folder to remove",()=>{
 const owner={pid:4242,startMs:Date.UTC(2026,10,28,19,0,0),command:"bun repo cargo build",atMs:1_000_000};
 const named=agentSessionLockErrorV1("s1","/x/s1.lock",owner,5000,1_090_000).message;
 for(const part of["pid 4242","2026-11-28T19:00:00.000Z","bun repo cargo build","5 s","90 s","Agent-Sitzung s1","Pid 4242"])expect(named,part).toContain(part);
 const unknown=agentSessionLockErrorV1("s1","/x/s1.lock",undefined,5000,1).message;
 expect(unknown).toContain("/x/s1.lock");expect(unknown).toContain("Sperrordner");
});

test("the lock of a dead holder is reclaimed at once, the session store works on",()=>{
 const store=agentSessionStoreV1(scratch,"w1");mkdirSync(store.directory,{recursive:true});
 const dead=spawnSync(process.execPath,["--eval","0"]),lock=join(store.directory,"sdead.lock");
 mkdirSync(lock);writeFileSync(join(lock,"owner"),JSON.stringify({pid:dead.pid,startMs:ownProcessIdentityV1().startMs,command:"gone",atMs:Date.now()}));
 const started=Date.now();
 expect(setAgentSessionCapabilityV1(store,"sdead",{} as never)).toBeUndefined();
 expect(Date.now()-started,"no wait for the stale time").toBeLessThan(2000);
 expect(existsSync(lock)).toBe(false);
});
