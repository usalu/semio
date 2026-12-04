import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";
import { Database } from "bun:sqlite";
const [root, binary, store] = process.argv.slice(2);
const domain=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=path=>import(pathToFileURL(join(domain,path)).href);
const fixture=JSON.parse(readFileSync(join(domain,"🚢️fleet-status/⌨️command/🗓️scheduler/🧪️tests/🔣️.json")));
const { fleetFactOfSnapshotV1 }=await load("🗓️scheduler/🟦️.ts");
const { runFleetCliV1 }=await load("🚢️fleet-status/⌨️command/🟦️.ts");
const sql = new Database(":memory:");
const p=sql.query("select cast(round(100*json_extract(value,'$.share')) as integer) as percent from json_each(?) order by key").all(JSON.stringify(fixture.snapshot.perAgentShare));
assert.deepEqual(p.map(x=>x.percent),fixture.expected.percent);
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_SCHEDULER_DIRECTORY:store};
async function reference(options, ports={}){
  const lines=[]; const code=await runFleetCliV1(root,["status","--section=scheduler",...options],env,line=>lines.push(line),ports);
  assert.equal(code,0);return lines.join("\n")+"\n";
}
const result=JSON.parse(await reference(["--json"],{readers:{scheduler:async()=>({scheduler:fleetFactOfSnapshotV1(fixture.snapshot)})}})).sections.scheduler;
for(const field of ["running","queued","waiting","sharedTickets","longestWaitSeconds"])assert.equal(result[field],fixture.expected[field]);
assert.deepEqual(result.agents.map(x=>x.percent),fixture.expected.percent);
if(binary){
 for(const flags of [["--json"],["--lang=en"],["--lang=de"]]){
  const expected=await reference(flags);
  const probe=spawnSync(resolve(binary),["fleet","status","--section=scheduler",...flags],{env,encoding:"utf8",timeout:6000});assert.equal(probe.status,0,probe.stderr);
  if(flags.includes("--json"))assert.deepEqual(JSON.parse(probe.stdout).sections,JSON.parse(expected).sections);else assert.equal(probe.stdout,expected);
 }
}
console.log("Passed scheduler section, independent SQLite shares and public output");
