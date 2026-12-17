import {appendFileSync, mkdirSync, readFileSync, writeFileSync, existsSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";

/** 🔌️ Passive correlation: `sample [maxSec]` polls every outlet channel (read-only `Switch.GetStatus`) every 2 s and dumps the CPU busy rings of the fleet every 100 s into `🗑️generated/`; `correlate` prints Pearson r per worker and outlet. */
const HERE = dirname(fileURLToPath(import.meta.url)), OUT = join(HERE, "🗑️generated"), STORE = "/Users/Shared/semio-store/v1/origins";
const RESOURCES = pathToFileURL(join(HERE, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🌡️resources/🟨️.mjs")).href;
const DEVICES = {
  "shellypstripg4-d885acec7c04": ["192.168.178.159", 4], "shellypstripg4-e8f60a63969c": ["192.168.178.129", 4],
  "shellypstripg4-d885aced6718": ["192.168.178.181", 4], "shellypstripg4-d885acf15258": ["192.168.178.145", 4],
  "shellypstripg4-e8f60a6396c8": ["192.168.178.155", 4], "shellyplugmg3-083af2d66420": ["192.168.178.167", 1],
  "shellyplugmg3-083af2d66674": ["192.168.178.191", 1], "shellyplugmg3-b81f3f53aa58": ["192.168.178.158", 1],
};
const DECLARED = new Set((process.env.PULSE_DECLARED ?? "shellyplugmg3-083af2d66674.0,shellyplugmg3-083af2d66420.0,shellyplugmg3-b81f3f53aa58.0,shellypstripg4-d885acf15258.0").split(",").filter(Boolean));
const WORKERS = ["m02", "m03", "m07", "m11", "m13", "m14", "m15", "m06", "m08", "m10", "m12", "m16", "m17", "m18", "m19", "m20"].map(n => `g1-${n}`);
const keys = Object.entries(DEVICES).flatMap(([d, [, n]]) => Array.from({length: n}, (_, c) => `${d}.${c}`)).filter(k => !DECLARED.has(k));
const BIN = 2000;
const read = async key => {
  const at = key.lastIndexOf("."), d = key.slice(0, at), c = key.slice(at + 1);
  try {
    const j = await (await fetch(`http://${DEVICES[d][0]}/rpc/Switch.GetStatus?id=${c}`, {signal: AbortSignal.timeout(1500)})).json();
    return [key, {w: j.apower, on: j.output}];
  } catch {return [key, null];}
};
const dumpRings = async () => {
  const {decodeRingHeaderV1, decodeRingSlotV1} = await import(RESOURCES);
  const {readFileSync: rf} = await import("node:fs");
  const rows = {};
  for (const w of WORKERS) {
    try {
      const b = rf(join(STORE, w, "metrics/t0.ring")), h = decodeRingHeaderV1(b);
      if (!h) continue;
      const names = b.toString("utf8", 64, 64 + h.namesBytes).split("\n");
      rows[w] = [];
      for (let i = 0; i < h.slots; i++) {
        const s = decodeRingSlotV1(b.subarray(h.dataOffset + i * h.slotBytes, h.dataOffset + (i + 1) * h.slotBytes), h, names, ["host.cpu.busy"]);
        const v = s.values.get("host.cpu.busy");
        if (s.atMs && v) rows[w].push([s.atMs, v.sum / v.count]);
      }
    } catch {}
  }
  appendFileSync(join(OUT, "rings.jsonl"), JSON.stringify({t: Date.now(), rows}) + "\n");
};
const pearson = (a, b) => {
  const n = a.length; if (n < 20) return null;
  const ma = a.reduce((s, x) => s + x, 0) / n, mb = b.reduce((s, x) => s + x, 0) / n;
  let sab = 0, saa = 0, sbb = 0;
  for (let i = 0; i < n; i++) { sab += (a[i] - ma) * (b[i] - mb); saa += (a[i] - ma) ** 2; sbb += (b[i] - mb) ** 2; }
  return saa < 1e-9 || sbb < 1e-9 ? null : sab / Math.sqrt(saa * sbb);
};
const lines = f => readFileSync(join(OUT, f), "utf8").trim().split("\n").filter(Boolean).map(l => JSON.parse(l));
const [mode, max = "720"] = process.argv.slice(2);
mkdirSync(OUT, {recursive: true});
if (mode === "sample") {
  const start = Date.now();
  writeFileSync(join(OUT, "outlets.jsonl"), ""); writeFileSync(join(OUT, "rings.jsonl"), "");
  let lastRing = 0;
  while (Date.now() - start < Number(max) * 1000) {
    const tick = Date.now();
    appendFileSync(join(OUT, "outlets.jsonl"), JSON.stringify({t: tick, rows: Object.fromEntries(await Promise.all(keys.map(read)))}) + "\n");
    if (tick - lastRing > 100000) { lastRing = tick; await dumpRings(); }
    await new Promise(r => setTimeout(r, Math.max(0, 2000 - (Date.now() - tick))));
  }
  await dumpRings();
} else if (mode === "correlate") {
  const outlets = lines("outlets.jsonl"), rings = lines("rings.jsonl");
  const start = outlets[0].t, end = outlets.at(-1).t;
  const cpu = {};
  for (const {rows} of rings) for (const [w, list] of Object.entries(rows)) { cpu[w] ??= new Map(); for (const [at, v] of list) cpu[w].set(at, v); }
  const bins = (pairs) => { const m = new Map(); for (const [t, v] of pairs) { const k = Math.floor(t / BIN); const e = m.get(k) ?? [0, 0]; e[0] += v; e[1]++; m.set(k, e); } return new Map([...m].map(([k, [s, n]]) => [k, s / n])); };
  const measurable = {};
  for (const w of WORKERS) {
    const m = (() => { try {return JSON.parse(readFileSync(join(STORE, w, "memory.json"), "utf8")).atMs;} catch {return 0;} })();
    const slots = [...(cpu[w] ?? [])].filter(([t]) => t >= start && t <= end);
    const fresh = Date.now() - m < 60000;
    const stdev = (() => { const v = slots.map(x => x[1]); const mu = v.reduce((s, x) => s + x, 0) / (v.length || 1); return Math.sqrt(v.reduce((s, x) => s + (x - mu) ** 2, 0) / (v.length || 1)); })();
    measurable[w] = {fresh, ageS: Math.round((Date.now() - m) / 1000), slots: slots.length, cpuStd: +stdev.toFixed(2), series: bins(slots)};
  }
  const power = {};
  for (const k of keys) {
    const pts = outlets.filter(s => s.rows[k]).map(s => [s.t, s.rows[k].w]);
    const on = outlets.at(-1).rows[k]?.on ?? false, ws = pts.map(p => p[1]);
    power[k] = {on, n: pts.length, mean: +(ws.reduce((s, x) => s + x, 0) / (ws.length || 1)).toFixed(2), series: bins(pts)};
  }
  const r = {};
  for (const w of WORKERS) {
    r[w] = {};
    for (const k of keys) {
      let best = {r: null, lag: 0, n: 0};
      for (const lag of [-1, 0, 1]) {
        const a = [], b = [];
        for (const [bin, v] of measurable[w].series) { const p = power[k].series.get(bin + lag); if (p !== undefined) { a.push(v); b.push(p); } }
        const c = pearson(a, b);
        if (c !== null && (best.r === null || c > best.r)) best = {r: c, lag, n: a.length};
      }
      r[w][k] = best;
    }
  }
  writeFileSync(join(OUT, "correlation.json"), JSON.stringify({start, end, measurable: Object.fromEntries(Object.entries(measurable).map(([w, m]) => [w, {...m, series: undefined}])), power: Object.fromEntries(Object.entries(power).map(([k, p]) => [k, {...p, series: undefined}])), r}, null, 1));
  console.log(JSON.stringify({windowS: (end - start) / 1000, measurable: Object.fromEntries(Object.entries(measurable).map(([w, m]) => [w, {...m, series: undefined}]))}));
}
