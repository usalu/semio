import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import{readyStageQuietLineV1,readyStageQuietV1,readyStageWatchV1,type ReadyStageWatchV1}from"../🟦️.ts";

/** 🧱️ Contract: a stage waits only for the quiet of its own input digest, bounded from the moment it went stale; the waits of every replay equal the hand-written vectors and an independent Python model.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,"..");
const oracle=()=>{const run=spawnSync("repo",["tools","exec","--light","python","--","-I",join(here,"🐍️.py"),join(here,"..","🌬️source-in-flux","🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const replay=(looks:readonly {now:number;digest:string;done?:string}[]):number[]=>{
 let watch:ReadyStageWatchV1|undefined;
 return looks.map(look=>{watch=readyStageWatchV1(watch,{digest:look.digest,doneDigest:look.done,now:look.now});return readyStageQuietV1({watch,now:look.now});});
};
test("the waits of every replay equal the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.replay.forEach((row,index)=>{
  expect(replay(row.looks),row.name).toEqual(row.want);
  expect(expected.replay[index],row.name).toEqual(row.want);
 });
});
test("an unknown stage never waits",()=>{
 expect(readyStageQuietV1({watch:undefined,now:5})).toBe(0);
});
test("the waiting line names the stage in both languages and its own inputs",()=>{
 const line=readyStageQuietLineV1("repo-mcp",{digest:"b",changedMs:1000,staleSinceMs:1000},4000);
 expect(line).toContain("stage repo-mcp: its own inputs changed 3 s ago");
 expect(line).toContain("Stufe repo-mcp: ihre eigenen Eingaben änderten sich vor 3 s");
});
