/** 💓️ Contract: whether a recorded command still runs is asked of the kernel, and of the process table only for a process the kernel does not name; a start that was read as later is not asked again, a look that failed is. Compared with `ps` for a real process.
 * @see ./🟨️status.mjs
 * @see ./🧪️process-alive.json */
import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {processAliveV1} from "./🟨️status.mjs";
import rows from "./🧪️process-alive.json" with {type: "json"};

test("every case is judged as declared, look by look, with the questions to the table it may cost", () => {
  if (process.platform === "win32") return;
  for (const row of rows) {
    const answers = [...row.table], later = new Set<string>();
    let asked = 0;
    const look = () => processAliveV1(process.pid, row.atMs, process.platform, 101_000, {later, start: () => row.start ?? undefined, table: () => { asked++; return answers.shift()!; }});
    expect([row.id, row.alive.map(look), asked]).toEqual([row.id, row.alive, row.asked]);
  }
});

test("the kernel and ps agree on a process of this account, and one that ended is not alive", () => {
  if (process.platform === "win32") return;
  const now = Date.now(), table = spawnSync("ps", ["-o", "etime=", "-p", String(process.pid)], {encoding: "utf8"});
  expect(table.status).toBe(0);
  for (const atMs of [now, now - 86_400_000]) expect(processAliveV1(process.pid, atMs)).toBe(processAliveV1(process.pid, atMs, process.platform, now, {later: new Set(), start: () => undefined, table: () => table}));
  expect(processAliveV1(spawnSync("true").pid!, 1)).toBe(false);
});
