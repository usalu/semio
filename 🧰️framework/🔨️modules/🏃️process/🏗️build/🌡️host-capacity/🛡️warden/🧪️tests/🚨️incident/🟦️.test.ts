import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
import {commitWardenCancelIntentV1} from "../../🔁️loop/🟦️.ts";

test("intent is recorded before signal and evidence failure never blocks the attempt",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=oracle.stdout.trim().split("\n").map(line=>JSON.parse(line));
 for(const row of fixture.cases){const events:string[]=[],record={phase:"intent"},stored:unknown[]=[];
  const result=commitWardenCancelIntentV1(record,()=>{events.push("intent");if(row.write==="fail")throw Error("disk full");stored.push(record);},()=>{events.push("signal");return row.signal!=="refuse";},()=>events.push("report"));
  expect(events).toEqual(row.events);expect(Boolean(stored.length)).toBe(expected.find(entry=>entry.name===row.name).persisted);expect(result).toBe(row.signal!=="refuse");if(stored.length)expect(stored[0]).toEqual({phase:"intent"});
 }
});
