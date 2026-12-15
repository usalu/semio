/** 🛰️ A daemon moves onto the newest sealed snapshot of the store (complete by construction), a self-check that fails on a missing import of a half-applied tree is `incomplete` and retried, never a recorded refusal. Vectors are the refusals the fleet published on 2026-12-09. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {blamesCheckV1,incompleteCheckV1} from "../../🚦️canary/🟦️.ts";
import {retryableCheckV1} from "../../🩺️attest/🟦️.ts";
import {CODE_RESTART_POLICY_V1,CODE_SNAPSHOT_STALE_MILLISECONDS_V1,codeDirectoryV1,codeSnapshotStaleV1,pinEventVersionV1,storeCodeDirectoryV1,verifyCodeSnapshotV1} from "../../🛡️resilience/🟦️.ts";
import {newerCodeStepsV1,sealedSelfCheckV1,stagedUpgradeStepsV1,upgradeCandidateV1} from "../🆕️newer-code/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const temp=(label:string):string=>{const root=mkdtempSync(join(tmpdir(),`upgrade-${label}-`));roots.push(root);return root;};
const digest=(index:number):string=>index.toString(16).padStart(64,"0");
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const snapshot=(store:string,index:number,createdMs:number,delivered:Record<string,string>,bridge:boolean=false):void=>{
 const files=bridge?delivered:{"m/🔁️replica/📜️script.ts":"entry",...delivered};
 const directory=join(storeCodeDirectoryV1(store),digest(index));
 for(const [path,text] of Object.entries(files)){mkdirSync(join(directory,"files",...path.split("/").slice(0,-1)),{recursive:true});writeFileSync(join(directory,"files",...path.split("/")),text);}
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest:digest(index),createdMs,moduleRoot:"m",files:Object.entries(files).map(([path,text])=>({path,bytes:Buffer.byteLength(text),sha256:sha(text),executable:false}))}));
};

test("a self-check that misses a module or a file is incomplete and retried; real faults and timeouts keep their meaning",()=>{
 const published="self-check exited with 1: Cannot find module '../🧯️delete-breaker/🗑️ledger/🟦️.ts' imported from /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts";
 const windows="self-check exited with 1: Cannot find module '../🧯️delete-breaker/🗑️ledger/🟦️.ts' imported from C:\\semio\\🔁️replica\\⌨️command\\🟦️.ts";
 for(const reason of [published,windows]){expect(incompleteCheckV1(reason)).toBe(true);expect(blamesCheckV1(reason)).toBe(false);expect(retryableCheckV1(reason)).toBe(true);}
 const fault="self-check exited with 1: 🔁️replica/🏃️daemon/🛟️supervise/📖️texts/🔣️.json: languages must be a non-empty list of names";
 expect([incompleteCheckV1(fault),blamesCheckV1(fault),retryableCheckV1(fault)]).toEqual([false,true,false]);
 expect(blamesCheckV1("self-check timed out after 60 s")).toBe(false);
});

test("the upgrade candidate is the best intact snapshot sealed after the daemon started, never the running one",async()=>{
 const store=temp("store");
 snapshot(store,1,1000,{"a.ts":"one"});snapshot(store,2,3000,{"a.ts":"two"});snapshot(store,3,5000,{"a.ts":"three"});
 expect((await upgradeCandidateV1(store,digest(9),2000))?.digest).toBe(digest(3));
 expect(await upgradeCandidateV1(store,digest(3),2000)).toMatchObject({digest:digest(2)});
 expect(await upgradeCandidateV1(store,digest(3),4000)).toBeUndefined();
 await pinEventVersionV1(store,digest(2));
 expect((await upgradeCandidateV1(store,digest(9),2000))?.digest).toBe(digest(2));
 writeFileSync(join(storeCodeDirectoryV1(store),digest(2),"files","a.ts"),"torn");
 expect((await upgradeCandidateV1(store,digest(9),2000))?.digest).toBe(digest(3));
});

test("the upgrade installs the whole snapshot beside the worktree, never writes the worktree and refuses code that fails its self-check",async()=>{
 const store=temp("store"),worktree=temp("tree");
 snapshot(store,7,9000,{"agreed.ts":"snapshot","newer.ts":"old content","fresh/new.ts":"added"});
 writeFileSync(join(worktree,"agreed.ts"),"stale");writeFileSync(join(worktree,"newer.ts"),"newer content from the journal");
 const adopted:string[]=[];let restarted=false;
 const steps=stagedUpgradeStepsV1({worktree,storeRoot:store,originId:"w",groupId:"g1"} as never,async()=>{restarted=true;},value=>adopted.push(value),5000);
 const live=new AbortController().signal;await steps.fetch(live);await steps.validate(live);await steps.apply(live);await steps.settle(live);
 expect(adopted).toEqual([digest(7)]);
 const local=join(codeDirectoryV1(worktree),digest(7));
 expect(await verifyCodeSnapshotV1(local)).toBeNull();
 expect(readFileSync(join(local,"files","fresh","new.ts"),"utf8")).toBe("added");
 expect(readFileSync(join(worktree,"agreed.ts"),"utf8")).toBe("stale");
 expect(readFileSync(join(worktree,"newer.ts"),"utf8")).toBe("newer content from the journal");
 expect(existsSync(join(worktree,"fresh","new.ts"))).toBe(false);
 await expect(steps.check(live)).rejects.toThrow(/self-check of the sealed code failed/u);
 expect(existsSync(join(worktree,".cache","f","boot","sealed-run.json"))).toBe(false);
 await steps.arm(live);await steps.restart(live);
 expect(JSON.parse(readFileSync(join(worktree,".cache","f","boot","sealed-run.json"),"utf8"))).toMatchObject({version:1,digest:digest(7)});
 expect(restarted).toBe(true);
});

test("the worktree recovery applies the sealed code, checks it and arms a receive-only restart, so the applied files are never published over a fleet head",async()=>{
 const store=temp("store"),worktree=temp("tree");
 snapshot(store,4,9000,{"code.ts":"sealed"});
 writeFileSync(join(worktree,"code.ts"),"local");
 const steps=newerCodeStepsV1({worktree,storeRoot:store,originId:"w",groupId:"g1"} as never,async()=>{},()=>12_345);
 const live=new AbortController().signal;
 await steps.fetch(live);await steps.validate(live);
 await expect(steps.check(live)).rejects.toThrow(/differs at/u);
 await steps.apply(live);await steps.check(live);
 expect(readFileSync(join(worktree,"code.ts"),"utf8")).toBe("sealed");
 const marker=join(worktree,".cache","f","boot","rebaseline.json");
 expect(existsSync(marker)).toBe(false);
 await steps.arm(live);
 expect(JSON.parse(readFileSync(marker,"utf8"))).toMatchObject({version:1,atMs:12_345,by:"newer-code",reason:"applied"});
});

test("a daemon publishes its code when the newest snapshot of the store is stale, however its own code churns",async()=>{
 const store=temp("store");
 expect(await codeSnapshotStaleV1(store,10_000_000,1_800_000)).toBe(true);
 snapshot(store,1,9_000_000,{"a.ts":"one"});
 expect(await codeSnapshotStaleV1(store,10_000_000,1_800_000)).toBe(false);
 expect(await codeSnapshotStaleV1(store,9_000_000+1_800_000,1_800_000)).toBe(true);
 expect(CODE_SNAPSHOT_STALE_MILLISECONDS_V1).toBe(1_800_000);
 expect(CODE_RESTART_POLICY_V1.stableMilliseconds).toBeGreaterThanOrEqual(600_000);
});

test("a bridge snapshot that only delivers files is never the upgrade candidate of a daemon that can take whole snapshots",async()=>{
 const store=temp("store");
 snapshot(store,1,1000,{});
 snapshot(store,2,9000,{".cache/f/code/x/sealed.json":"{}"},true);
 expect((await upgradeCandidateV1(store,digest(9),0))?.digest).toBe(digest(1));
});

test("the self-check of a sealed snapshot runs inside the snapshot with its own boot root, whatever the daemon environment points at",()=>{
 const local=join(tmpdir(),"sealed","a".repeat(64)),run=sealedSelfCheckV1(local,"m",5000);
 expect(run.cwd).toBe(join(local,"files"));
 expect(run.args[0]).toBe(join(local,"files","m","🔁️replica","📜️script.ts"));
 expect(run.environment).toMatchObject({SEMIO_FLEET_BOOT_ROOT:join(local,"files"),SEMIO_FLEET_BOOT_BASE:""});
 expect(run.args.slice(1)).toEqual(["self-check","--boot-seconds","3"]);
});
