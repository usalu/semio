import fs from "node:fs";
import timers from "node:timers";
import timersPromises from "node:timers/promises";
const out = process.env.SPIN_PROBE_OUT, counts = new Map<string, number>(), totals = new Map<string, number>();
let tick = 0;
/** 🔬️ Samples the JS call site of every timer and synchronous filesystem call so a spinning loop shows by caller. */
const note = (kind: string): void => {
  totals.set(kind, (totals.get(kind) ?? 0) + 1);
  if (++tick % 25) return;
  const stack = (new Error().stack ?? "").split("\n").slice(3, 9).map(line => line.trim().replace(/\(?file:\/\/\/.*\/([^/]+:\d+:\d+)\)?/u, "$1")).join(" < ");
  const key = kind + " " + stack;
  counts.set(key, (counts.get(key) ?? 0) + 1);
};
if (out) {
  for (const name of ["setTimeout", "setImmediate", "setInterval"] as const) {
    const original = (globalThis as any)[name];
    (globalThis as any)[name] = function (this: unknown, ...args: unknown[]) { note(name); return original.apply(this, args); };
  }
  const delayOriginal = timersPromises.setTimeout;
  (timersPromises as any).setTimeout = (...args: unknown[]) => { note("promises.setTimeout"); return (delayOriginal as any)(...args); };
  void timers;
  for (const name of ["readdirSync", "statSync", "readFileSync", "openSync", "lstatSync", "existsSync", "readSync", "writeSync", "appendFileSync", "writeFileSync"] as const) {
    const original = (fs as any)[name];
    (fs as any)[name] = function (this: unknown, ...args: unknown[]) { note("fs." + name); return original.apply(this, args); };
  }
  const dump = () => {
    const top = [...counts].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([key, count]) => count + "x " + key);
    try { fs.appendFileSync(out + "." + process.pid, JSON.stringify({ at: new Date().toISOString(), cmd: process.argv.slice(1, 3), totals: Object.fromEntries(totals), top }, null, 1) + "\n"); } catch {}
    counts.clear(); totals.clear();
  };
  setInterval(dump, 20000).unref();
}
