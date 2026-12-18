/** 🔥️ CPU profile of a cold load (4x CPU desktop by default, unthrottled network) against the unminified analysis build; prints the heaviest inclusive functions. Usage: node loadprof.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const profileName = process.argv[2] ?? "desktop";
const s = await open(profileName, { origin: process.argv[3] ?? "http://127.0.0.1:6064", network: false });
const { page, cdp } = s;
await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 1000 }); await cdp.send("Profiler.start");
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(7000);
const { profile } = await cdp.send("Profiler.stop");
const byId = new Map(profile.nodes.map((n) => [n.id, n])); const parent = new Map();
for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const selfT = new Map(); profile.samples.forEach((id, i) => selfT.set(id, (selfT.get(id) ?? 0) + (profile.timeDeltas[i] ?? 0)));
const inc = new Map();
for (const [id, t] of selfT) { const seen = new Set(); for (let c = id; c !== undefined; c = parent.get(c)) { const f = byId.get(c).callFrame; const k = `${f.functionName || "(anon)"} ${decodeURIComponent(f.url.split("/").pop())}:${f.lineNumber}`; if (!seen.has(k)) { seen.add(k); inc.set(k, (inc.get(k) ?? 0) + t); } } }
console.log([...inc].sort((a, b) => b[1] - a[1]).slice(0, 60).filter(([k]) => !/performUnit|beginWork|renderWith|updateFunction|workLoop|recursively|reconcile/.test(k)).map(([k, v]) => `${(v / 1000).toFixed(0)}ms ${k}`).join("\n"));
await s.browser.close();
