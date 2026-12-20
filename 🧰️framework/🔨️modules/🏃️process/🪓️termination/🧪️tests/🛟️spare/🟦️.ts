/** 🛟️ Contract: the processes named in `spare` and everything below them are left out of a termination, matched by pid and creation time; the answer equals the independent Python oracle and a real tree really leaves the spared launcher alive.
 * @see ../../🟦️.ts */
import { expect, test } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import { join } from "node:path";
import { terminateOwnedProcessTreeGracefullyV1, withoutSparedRowsV1 } from "../../🟦️.ts";
import cases from "./🧫️cases.json" with { type: "json" };

const rowsOf = (rows: readonly (readonly number[])[]) => rows.map(([pid, parent, group, startMs]) => ({ pid: pid!, parent: parent!, group: group!, depth: 0, startMs: startMs! }));
const spareOf = (spare: readonly (readonly number[])[]) => spare.map(([pid, startMs]) => ({ pid: pid!, startMs: startMs! }));

test("the spared rows equal the fixture and an independent Python oracle", () => {
  for (const row of cases) expect(withoutSparedRowsV1(rowsOf(row.rows), spareOf(row.spare)).map((owned) => owned.pid), row.name).toEqual(row.expect);
  const run = spawnSync("python3", ["-I", join(import.meta.dir, "🐍️.py")], { input: JSON.stringify({ cases }), encoding: "utf8" });
  expect(run.status, run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(cases.map((row) => row.expect));
});

test.skipIf(process.platform === "win32")("a real launcher below the root survives the termination of the tree while the root and its other child end", async () => {
  const sleeper = ["-e", "setInterval(()=>{},1000)"];
  const root = spawn(process.execPath, ["-e", `const {spawn}=require("node:child_process");const a=spawn(process.execPath,${JSON.stringify(sleeper)},{stdio:"ignore",detached:true});const b=spawn(process.execPath,${JSON.stringify(sleeper)},{stdio:"ignore",detached:true});console.log(a.pid+" "+b.pid);setInterval(()=>{},1000)`], { stdio: ["ignore", "pipe", "ignore"] });
  const line: string = await new Promise((done) => root.stdout!.once("data", (chunk) => done(String(chunk))));
  const [launcher, other] = line.trim().split(" ").map(Number) as [number, number];
  const lives = (pid: number) => { try { process.kill(pid, 0); return true; } catch { return false; } };
  try {
    await terminateOwnedProcessTreeGracefullyV1(root.pid!, { graceMilliseconds: 1500, spare: [{ pid: launcher, startMs: 0 }] });
    await new Promise((done) => setTimeout(done, 300));
    expect(lives(root.pid!)).toBe(false);
    expect(lives(other)).toBe(false);
    expect(lives(launcher)).toBe(true);
  } finally {
    for (const pid of [launcher, other]) try { process.kill(pid, "SIGKILL"); } catch {}
    try { root.kill("SIGKILL"); } catch {}
  }
}, 30000);
