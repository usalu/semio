/** 🔥️ CPU profile of a cold load against a served build; prints heaviest functions by self time and the number of calls of the layout-forcing ones. Usage: node selfprof.mjs [profile] [origin] [top] */
import { open, sleep } from "./lib.mjs";
const profileName = process.argv[2] ?? "mobile";
const s = await open(profileName, { origin: process.argv[3] ?? "http://127.0.0.1:6064", network: false });
const { page, cdp } = s;
await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 500 }); await cdp.send("Profiler.start");
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(7000);
const { profile } = await cdp.send("Profiler.stop");
const selfT = new Map(); const byId = new Map(profile.nodes.map((n) => [n.id, n]));
profile.samples.forEach((id, i) => { const f = byId.get(id).callFrame; const k = `${f.functionName || "(anon)"} ${decodeURIComponent(f.url.split("/").pop())}:${f.lineNumber}`; selfT.set(k, (selfT.get(k) ?? 0) + (profile.timeDeltas[i] ?? 0)); });
console.log([...selfT].sort((a, b) => b[1] - a[1]).slice(0, Number(process.argv[4] ?? 40)).map(([k, v]) => `${(v / 1000).toFixed(0)}ms ${k}`).join("\n"));
await s.browser.close();
