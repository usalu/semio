/** 🛰️ A daemon moves onto the newest sealed snapshot of the store (complete by construction), a self-check that fails on a missing import of a half-applied tree is `incomplete` and retried, never a recorded refusal. Vectors are the refusals the fleet published on 2026-12-09. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {blamesCheckV1,incompleteCheckV1} from "../../🚦️canary/🟦️.ts";
import {retryableCheckV1} from "../../🩺️attest/🟦️.ts";
import {pinEventVersionV1,storeCodeDirectoryV1} from "../../🛡️resilience/🟦️.ts";
import {upgradeCandidateV1,upgradeStepsV1} from "../🆕️newer-code/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const temp=(label:string):string=>{const root=mkdtempSync(join(tmpdir(),`upgrade-${label}-`));roots.push(root);return root;};
const digest=(index:number):string=>index.toString(16).padStart(64,"0");
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const snapshot=(store:string,index:number,createdMs:number,files:Record<string,string>):void=>{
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

test("the upgrade writes only the files the journal agrees with and never reverts a newer file; the recovery steps do nothing",async()=>{
 const store=temp("store"),worktree=temp("tree");
 snapshot(store,7,9000,{"agreed.ts":"snapshot","newer.ts":"old content","fresh/new.ts":"added"});
 writeFileSync(join(worktree,"agreed.ts"),"stale");writeFileSync(join(worktree,"newer.ts"),"newer content from the journal");
 const adopted:string[]=[];let restarted=false;
 const steps=upgradeStepsV1({worktree,storeRoot:store,originId:"w",groupId:"g1"} as never,async()=>{restarted=true;},(path,sha256)=>path!=="newer.ts"||sha256===sha("newer content from the journal"),value=>adopted.push(value));
 await steps.fetch();await steps.validate();await steps.apply();await steps.settle();await steps.dryRun();await steps.adopt();await steps.restart();
 expect(adopted).toEqual([digest(7)]);expect(restarted).toBe(true);
 expect(readFileSync(join(worktree,"agreed.ts"),"utf8")).toBe("snapshot");
 expect(readFileSync(join(worktree,"newer.ts"),"utf8")).toBe("newer content from the journal");
 expect(readFileSync(join(worktree,"fresh","new.ts"),"utf8")).toBe("added");
 expect(existsSync(join(worktree,".cache","f","lost"))).toBe(true);
});
