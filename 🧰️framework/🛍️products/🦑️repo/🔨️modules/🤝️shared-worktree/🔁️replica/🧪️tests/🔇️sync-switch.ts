/** 🔇️ Contract: only a missing switch file means sync is on; a pause (deliberate, temporary or unmarked) survives a torn, empty, mistyped or unreadable file, so no restart, rebaseline or repair lifts it by reading it wrongly. The Rust daemon plays the same vectors (`sync_on`).
 * @see ./🧫️fixtures/🔇️sync-switch.json */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setSyncEnabledV1,syncEnabledV1} from "../🟦️.ts";
import vectors from "./🧫️fixtures/🔇️sync-switch.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const row of vectors)test(`sync switch vector: ${row.name}`,async()=>{
 const tree=mkdtempSync(join(tmpdir(),"replica-sync-switch-"));scratch.push(tree);
 mkdirSync(join(tree,".cache","f"),{recursive:true});
 const file=join(tree,".cache","f","sync.json");
 if(row.file==="text")writeFileSync(file,row.text!);
 if(row.file==="directory")mkdirSync(file);
 expect(await syncEnabledV1(tree)).toBe(row.enabled);
});

test("a deliberate pause written by the replica reads as a pause and ends only by an explicit on",async()=>{
 const tree=mkdtempSync(join(tmpdir(),"replica-sync-switch-"));scratch.push(tree);
 await setSyncEnabledV1(tree,false);
 expect(await syncEnabledV1(tree)).toBe(false);
 await setSyncEnabledV1(tree,true);
 expect(await syncEnabledV1(tree)).toBe(true);
});
