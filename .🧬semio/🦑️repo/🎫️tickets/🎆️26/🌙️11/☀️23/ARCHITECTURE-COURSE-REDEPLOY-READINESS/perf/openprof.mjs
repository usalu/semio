/** 🔬️ CPU-profiles opening the first quiz (identity dialog included) at 4x on the desktop profile and prints the hottest self-time frames and the inclusive ones. Usage: node openprof.mjs [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6066", network: false, cpu: 4 });
const { page, cdp } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview] [data-layered-card]", { timeout: 60000 });
await sleep(7000);
await page.evaluate(() => { location.hash = "energy"; });
await sleep(2500);
await page.getByRole("button", { name: /Starten/u }).first().click();
await sleep(1500);
const next = async () => { const b = page.locator("[role=dialog] button").last(); if (await b.count()) { await b.click().catch(() => {}); } };
await next(); await sleep(1200);
await cdp.send("Profiler.enable");
await cdp.send("Profiler.setSamplingInterval", { interval: 300 });
await cdp.send("Profiler.start");
await next();
await sleep(4000);
const { profile } = await cdp.send("Profiler.stop");
const byId = new Map(profile.nodes.map((n) => [n.id, n]));
const parent = new Map(); for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const self = new Map(); profile.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + (profile.timeDeltas[i] ?? 0)));
const label = (n) => `${n.callFrame.functionName || "(anon)"}@${decodeURIComponent(n.callFrame.url.split("/").pop() || "").slice(0, 14)}:${n.callFrame.lineNumber}:${n.callFrame.columnNumber}`;
const selfBy = new Map(); const inclBy = new Map();
for (const [id, t] of self) { const n = byId.get(id); selfBy.set(label(n), (selfBy.get(label(n)) ?? 0) + t); const seen = new Set(); for (let c = id; c !== undefined; c = parent.get(c)) { const k = label(byId.get(c)); if (!seen.has(k)) { seen.add(k); inclBy.set(k, (inclBy.get(k) ?? 0) + t); } } }
const show = (m, n) => [...m].sort((a, b) => b[1] - a[1]).slice(0, n).map(([k, v]) => `${(v / 1000).toFixed(0)}ms ${k}`).join("\n");
console.log("SELF\n" + show(selfBy, 14) + "\nINCLUSIVE\n" + show(inclBy, 30));
await s.browser.close();
