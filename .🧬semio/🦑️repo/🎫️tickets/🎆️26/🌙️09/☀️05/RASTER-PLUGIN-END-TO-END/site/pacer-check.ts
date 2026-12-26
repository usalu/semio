/** 🧪️ Plays the pacer's fixture cases on an injected clock, without the test runner: repo pacer-check.ts <ui-refresh folder> */
import { join, resolve } from "node:path";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const folder = join(resolve(process.argv[2]!), "⏱️progress-pacer");
const { createProgressRefreshPacerV1 } = await import(pathToFileURL(join(folder, "🟦️.ts")).href);
const fixture = JSON.parse(readFileSync(join(folder, "🧫️fixtures/🔣️.json"), "utf8"));
let failed = 0;
for (const item of fixture.cases) {
  let time = 0;
  const queue: { at: number; run: () => void }[] = [], applied: unknown[] = [];
  const setTimer = (run: () => void, milliseconds: number) => { const row = { at: time + milliseconds, run }; queue.push(row); return row; };
  const settle = async () => { for (let turn = 0; turn < 8; turn++) await Promise.resolve(); };
  const advance = async (to: number) => {
    for (;;) {
      queue.sort((left, right) => left.at - right.at);
      if (!queue.length || queue[0]!.at > to) break;
      const row = queue.shift()!;
      time = row.at;
      row.run();
      await settle();
    }
    time = to;
  };
  const pacer = createProgressRefreshPacerV1({
    apply: (scope: string[]) => (applied.push([time, scope]), new Promise<void>((done) => setTimer(done, item.duration))),
    merge: (owed: string[], next: string[]) => [...new Set([...owed, ...next])],
    now: () => time,
    setTimer,
    clearTimer: (row: unknown) => void queue.splice(queue.indexOf(row as never), 1),
  });
  for (const [at, scope] of item.requests) { await advance(at); pacer.request(scope); await settle(); }
  await advance(5000);
  const ok = JSON.stringify(applied) === JSON.stringify(item.applied);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${item.name}${ok ? "" : " " + JSON.stringify(applied)}`);
}
process.exit(failed ? 1 : 0);
