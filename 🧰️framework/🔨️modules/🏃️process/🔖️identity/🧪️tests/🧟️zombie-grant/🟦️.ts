import {expect, test} from "bun:test";
import cases from "./cases.json" with {type:"json"};
import {spawn, spawnSync} from "node:child_process";
import {once} from "node:events";
import * as typescript from "../../🟦️.ts";
import * as javascript from "../../🟨️.mjs";
import {alive as grantAlive} from "../../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";

for (const [name, identity] of [["TypeScript", typescript], ["MJS", javascript]] as const) {
 test(`${name} rejects same-birth zombies and keeps unknown states conservative`, () => {
  const birth = 123456, pid = 123;
  for (const row of cases) {
   const observed = row.observed === "reused" ? birth + 100000 : row.observed === "same" ? birth : row.observed;
   const world = {platform: row.platform as NodeJS.Platform, read: () => observed as number | "unknown", state: () => row.state ?? undefined};
   expect(identity.processRecordAliveV1(pid, row.birth ? birth : undefined, world)).toBe(row.alive);
  }
 });
 test(`${name} caches a combined process observation and refreshes it after two seconds`, () => {
  let calls = 0, now = 10000, state = "S";
  const world = {platform: "darwin" as const, exists: () => true, now: () => now, observe: () => { calls++; return {start: 123456, state}; }};
  expect(identity.processRecordAliveV1(987654, 123456, world)).toBe(true);
  state = "Z";
  expect(identity.processRecordAliveV1(987654, 123456, world)).toBe(true);
  expect(calls).toBe(1);
  now += 2001;
  expect(identity.processRecordAliveV1(987654, 123456, world)).toBe(false);
  expect(calls).toBe(2);
 });
}

test.skipIf(!["linux", "darwin"].includes(process.platform))("a real unreaped child is dead to the capacity grant probe", async () => {
 const parent = spawn("python3", ["-u", "-c", "import os,time\np=os.fork()\nif p==0: os._exit(0)\nprint(p,flush=True)\ntime.sleep(30)"], {stdio:["ignore","pipe","pipe"]});
 try {
  const [chunk] = await once(parent.stdout!, "data");
  const pid = Number(String(chunk).trim());
  expect(pid).toBeGreaterThan(1);
  let state = "";
  for (let attempt = 0; attempt < 100; attempt++) {
   state = spawnSync("ps", ["-o", "stat=", "-p", String(pid)], {encoding:"utf8"}).stdout.trim();
   if (state.startsWith("Z") || process.platform === "darwin" && state.startsWith("?") && state.includes("E")) break;
   await new Promise(resolve => setTimeout(resolve, 10));
  }
  expect(state.startsWith("Z") || process.platform === "darwin" && state.startsWith("?") && state.includes("E")).toBe(true);
  const birth = typescript.readProcessStartV1(pid);
  expect(typeof birth).toBe("number");
  expect(typescript.processRecordAliveV1(pid, birth)).toBe(false);
  expect(javascript.processRecordAliveV1(pid, birth)).toBe(false);
  expect(grantAlive(pid, birth as number)).toBe(false);
 } finally {
  parent.kill("SIGTERM");
  await once(parent, "exit").catch(() => undefined);
 }
}, 15000);
