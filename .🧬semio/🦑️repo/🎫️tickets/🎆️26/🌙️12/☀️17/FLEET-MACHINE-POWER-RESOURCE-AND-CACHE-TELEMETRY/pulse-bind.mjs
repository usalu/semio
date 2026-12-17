import {existsSync, readFileSync, writeFileSync, appendFileSync, mkdirSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";

/** 🔌️ Pulse binding: read-only Switch.GetStatus sampler and analyser. `sample <origin> [maxSec]` writes `🗑️generated/pulse-<origin>.jsonl` until `<origin>.end` exists; touch `<origin>.go` (ms) when the load starts. `analyze <origin>` prints the verdict. */
const HERE = dirname(fileURLToPath(import.meta.url)), OUT = join(HERE, "🗑️generated");
const DEVICES = {
  "shellypstripg4-d885acec7c04": ["192.168.178.159", 4], "shellypstripg4-e8f60a63969c": ["192.168.178.129", 4],
  "shellypstripg4-d885aced6718": ["192.168.178.181", 4], "shellypstripg4-d885acf15258": ["192.168.178.145", 4],
  "shellypstripg4-e8f60a6396c8": ["192.168.178.155", 4], "shellyplugmg3-083af2d66420": ["192.168.178.167", 1],
  "shellyplugmg3-083af2d66674": ["192.168.178.191", 1], "shellyplugmg3-b81f3f53aa58": ["192.168.178.158", 1],
};
const BOUND = new Set(["shellyplugmg3-083af2d66674.0", "shellyplugmg3-083af2d66420.0", "shellyplugmg3-b81f3f53aa58.0", "shellypstripg4-d885acf15258.0", ...(process.env.PULSE_BOUND ?? "").split(",").filter(Boolean)]);
const keys = Object.entries(DEVICES).flatMap(([d, [, n]]) => Array.from({length: n}, (_, c) => `${d}.${c}`)).filter(k => !BOUND.has(k));
const read = async key => {
  const at = key.lastIndexOf("."), d = key.slice(0, at), c = key.slice(at + 1);
  try {
    const r = await fetch(`http://${DEVICES[d][0]}/rpc/Switch.GetStatus?id=${c}`, {signal: AbortSignal.timeout(1500)});
    const j = await r.json();
    return [key, {w: j.apower, on: j.output}];
  } catch {return [key, null];}
};
const marker = (origin, name) => { const f = join(HERE, `🗑️generated/${origin}.${name}`); return existsSync(f) ? Number(readFileSync(f, "utf8")) || Date.now() : null; };
const mean = a => a.reduce((s, x) => s + x, 0) / (a.length || 1);
const [mode, origin, max = "240"] = process.argv.slice(2);
mkdirSync(OUT, {recursive: true});
if (mode === "sample") {
  const file = join(OUT, `pulse-${origin}.jsonl`), start = Date.now();
  writeFileSync(file, "");
  while (Date.now() - start < Number(max) * 1000 && !marker(origin, "end")) {
    const tick = Date.now();
    const rows = Object.fromEntries(await Promise.all(keys.map(read)));
    appendFileSync(file, JSON.stringify({t: tick, rows}) + "\n");
    await new Promise(r => setTimeout(r, Math.max(0, 2000 - (Date.now() - tick))));
  }
} else if (mode === "analyze") {
  const samples = readFileSync(join(OUT, `pulse-${origin}.jsonl`), "utf8").trim().split("\n").map(l => JSON.parse(l));
  const go = marker(origin, "go"), end = marker(origin, "end") ?? Infinity;
  const result = keys.map(k => {
    const base = samples.filter(s => s.t < go && s.rows[k]).map(s => s.rows[k].w);
    const during = samples.filter(s => s.t >= go && s.t <= end && s.rows[k]).map(s => s.rows[k].w).sort((a, b) => b - a);
    const top = during.slice(0, Math.max(1, Math.ceil(during.length / 2)));
    const last = [...samples].reverse().find(s => s.rows[k])?.rows[k];
    return {key: k, delta: mean(top) - mean(base), base: mean(base), on: last?.on ?? false, n: [base.length, during.length]};
  }).sort((a, b) => b.delta - a.delta);
  const [a, b] = result;
  const accepted = a.delta >= 8 && a.delta >= 2.5 * Math.max(b.delta, 0.0001) && a.on;
  console.log(JSON.stringify({origin, accepted, best: a, second: b, top5: result.slice(0, 5)}, null, 1));
}
