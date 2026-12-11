import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readRestartV1,restartDueV1,writeRestartV1} from "../../🩺️attest/🟦️.ts";
import {handledRestart,runV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-restart-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const fast={pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:50};
const directive=(nonce:string)=>({version:1 as const,originId:"a",by:"g1-server",nonce,wallMs:Date.now(),reason:"adopt the admission backoff"});

test("a restart directive is read with one file and runs once",async()=>{
 const store=temp("store");
 expect(await readRestartV1(store,"a")).toBeUndefined();
 await writeRestartV1(store,directive("0123456789abcdef"));
 expect((await readRestartV1(store,"a"))?.nonce).toBe("0123456789abcdef");
 expect(await readRestartV1(store,"b")).toBeUndefined();
 expect(restartDueV1(await readRestartV1(store,"a"),null)).toBe(true);
 expect(restartDueV1(await readRestartV1(store,"a"),"0123456789abcdef")).toBe(false);
 expect(restartDueV1(undefined,null)).toBe(false);
 await expect(writeRestartV1(store,{...directive("zz"),nonce:"zz"})).rejects.toThrow("Closed restart directive required");
});

test("a daemon exits to its supervisor on a new restart directive, records the nonce and does not exit again for the same nonce",async()=>{
 const store=temp("store"),worktree=temp("a"),options:ReplicaOptionsV1={worktree,storeRoot:store,originId:"a",groupId:"g1",...fast};
 mkdirSync(join(worktree,"src"),{recursive:true});writeFileSync(join(worktree,"src","a.txt"),"a\n");
 const supervisor=join(worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🔁️replica","🛟️supervisor","🟦️.ts");
 mkdirSync(dirname(supervisor),{recursive:true});writeFileSync(supervisor,"export const supervisor=1;\n");
 await seedV1(options);
 const run=async(milliseconds:number):Promise<{exited:boolean;events:ReplicaEventV1[]}>=>{
  const controller=new AbortController(),events:ReplicaEventV1[]=[],timer=setTimeout(()=>{controller.abort();},milliseconds);
  await runV1({...options,entryDirectory:temp("entry")},controller.signal,event=>{events.push(event);});
  clearTimeout(timer);
  return {exited:!controller.signal.aborted,events};
 };
 await writeRestartV1(store,directive("aaaaaaaaaaaaaaaa"));
 const first=await run(60_000);
 expect(first.exited).toBe(true);
 expect(first.events.some(event=>event.event==="restarting"&&event.reason==="directive")).toBe(true);
 expect(handledRestart(worktree)).toBe("aaaaaaaaaaaaaaaa");
 const again=await run(4_000);
 expect(again.exited).toBe(false);
 await writeRestartV1(store,directive("bbbbbbbbbbbbbbbb"));
 const next=await run(60_000);
 expect(next.exited).toBe(true);
 expect(handledRestart(worktree)).toBe("bbbbbbbbbbbbbbbb");
},180_000);
