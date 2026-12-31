/** 🗣️ What every machine itself says about taking the smallest unit, also while it is marked (`headroom` of its own load report), <readings> times, <seconds> apart. Read only. Usage, from the checkout root on the hub: bun own-answers.ts [<readings> [<seconds>]] */
import {readRemoteExecutionFleetLoadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";

const [readings = 1, seconds = 10] = process.argv.slice(2).map(Number);
const seen = new Map<string, {yes: number; all: number; free: number[]; load: number[]; queued: number[]; pressure: Set<string>}>();
for (let reading = 0; reading < readings; reading++) {
  if (reading > 0) await Bun.sleep(seconds * 1000);
  const {table} = await readRemoteExecutionFleetLoadV1({root: process.cwd(), environment: process.env, timeoutMilliseconds: 15000});
  for (const row of table.machines) {
    const kept = seen.get(row.origin) ?? {yes: 0, all: 0, free: [], load: [], queued: [], pressure: new Set<string>()};
    seen.set(row.origin, kept);
    kept.all++;
    if (row.headroom) kept.yes++;
    kept.free.push(row.freeMegabytes);
    kept.load.push(Math.round(row.load ?? -1));
    kept.queued.push(row.queued);
    kept.pressure.add(row.pressure);
  }
}
const span = (values: readonly number[]): string => `${Math.min(...values)}..${Math.max(...values)}`;
console.log(new Date().toTimeString().slice(0, 8));
for (const [origin, row] of [...seen].sort(([left], [right]) => left.localeCompare(right))) console.log(`${origin} yes ${row.yes}/${row.all} free MB ${span(row.free)} load ${span(row.load)} waiting ${span(row.queued)} ${[...row.pressure].join("/")}`);
