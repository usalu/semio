/** 🕳️ Records the hang after many undos and redos while it lasts: as soon as a key has had no effect for 1.5 s, a CPU profile of the busiest worker, the console of
 * the last 20 s, how long it goes on untouched, and in later hangs whether a mouse move or another key ends it.
 * With BAND=1 it records instead what the page offers: the stall band after 10 and 25 s, then "Restart" and whether the document comes back.
 * usage: undo-hang-run.mjs <url> <boxes> <most steps> <out folder> */
import { writeFileSync } from "node:fs";
import { close, session, shape, sleep } from "./checks-lib.mjs";

const [url, boxes = "10", most = "300", out = "."] = process.argv.slice(2);
const s = await session(url), { page } = s, lines = [];
page.on("console", m => { if (/probe|stood at|slots are full/.test(m.text())) console.log(new Date().toISOString().slice(11,19), m.text().slice(0,420)); }); page.on("console", m => lines.push([Date.now(), m.type(), m.text().slice(0, 900)]));
const count = () => Promise.race([page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape), sleep(60000).then(() => -1)]);
const until = async (n, ms) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(40)) if (await count() === n) return Date.now() - t; return -1; };
const cdp = await s.context.newCDPSession(page);
const traced = [];
cdp.on("Tracing.dataCollected", d => traced.push(...d.value));
const profile = async ms => {
  traced.length = 0;
  await cdp.send("Tracing.start", { traceConfig: { includedCategories: ["disabled-by-default-v8.cpu_profiler", "v8.execute"] }, transferMode: "ReportEvents" });
  await sleep(ms);
  const done = new Promise(resolve => cdp.once("Tracing.tracingComplete", resolve));
  await cdp.send("Tracing.end"); await done;
  return [...traced];
};
const summarise = (events, wall) => {
  const profiles = new Map();
  for (const e of events) {
    if (e.name !== "Profile" && e.name !== "ProfileChunk") continue;
    const key = `${e.pid} ${e.id}`, p = profiles.get(key) ?? profiles.set(key, { nodes: new Map(), samples: [] }).get(key), d = e.args.data;
    for (const node of d.cpuProfile?.nodes ?? []) p.nodes.set(node.id, { name: node.callFrame.functionName || `${(node.callFrame.url ?? "").split("/").pop()}:${node.callFrame.lineNumber}`, parent: node.parent });
    for (const [i, id] of (d.cpuProfile?.samples ?? []).entries()) p.samples.push([id, d.timeDeltas[i] / 1000]);
  }
  const resting = new Set(["(idle)", "(program)", "(root)"]);
  const busy = p => p.samples.reduce((sum, [id, ms]) => sum + (resting.has(p.nodes.get(id)?.name) ? 0 : ms), 0);
  const order = [...profiles.values()].sort((a, b) => busy(b) - busy(a));
  const report = [`profiled ${wall} ms of wall time; busy ms per thread: ${order.map(p => Math.round(busy(p))).join(", ") || "no profile"}`];
  for (const [at, p] of order.slice(0, 2).entries()) {
    const stack = id => { const names = []; for (let n = p.nodes.get(id); n; n = p.nodes.get(n.parent)) names.push(n.name); return names; };
    const self = new Map(), total = new Map(), callers = new Map(); let all = 0;
    for (const [id, ms] of p.samples) {
      const names = stack(id);
      if (!names.length || resting.has(names[0])) continue;
      all += ms; self.set(names[0], (self.get(names[0]) ?? 0) + ms);
      for (const name of new Set(names)) total.set(name, (total.get(name) ?? 0) + ms);
      const by = callers.get(names[0]) ?? callers.set(names[0], new Map()).get(names[0]), chain = names.slice(1, 5).join(" < ");
      by.set(chain, (by.get(chain) ?? 0) + ms);
    }
    const top = (map, n) => [...map].sort((a, b) => b[1] - a[1]).slice(0, n), row = ([name, ms]) => `${String(Math.round(ms)).padStart(7)} ms ${((100 * ms) / all).toFixed(1).padStart(5)} %  ${name.slice(0, 200)}`;
    report.push(`\n== thread ${at + 1}: ${Math.round(all)} ms busy`, "-- self", ...top(self, 30).map(row), "-- inclusive", ...top(total, 30).map(row), "-- callers of the heaviest",
      ...top(self, 12).flatMap(([name]) => top(callers.get(name), 2).map(([chain, ms]) => `${String(Math.round(ms)).padStart(7)} ms  ${name.slice(0, 80)}  <  ${chain.slice(0, 260)}`)));
  }
  return report.join("\n");
};
await s.open();
let steps = 0, hangs = 0;
for (let i = 0; i < Number(boxes); i++) { const n = await count(); await s.box(60 + (i * 37) % 170, 310 + (i % 3) * 12); if (await until(n + 1, 9000) >= 0) steps++; }
await s.click(680, 250);
const note = text => { console.log(text); writeFileSync(`${out}/undo-hang.log`, text + "\n", { flag: "a" }); };
note(`== ${new Date().toISOString()} ${url}: ${steps} boxes drawn`);
while (steps < Number(most) && hangs < 3) {
  const n = await count();
  let undone = false;
  for (const [chord, to] of [["Meta+z", n - 1], ["Meta+Shift+z", n]]) {
    if (hangs >= 3) break;
    const pressed = Date.now(); await page.keyboard.press(chord);
    if (await until(to, 1500) >= 0) { steps++; undone = true; continue; }
    hangs++;
    const since = () => ((Date.now() - pressed) / 1000).toFixed(1);
    note(`\nHANG ${hangs}: ${chord} without effect for ${since()} s after ${steps} effective steps (objects ${await count()}, wanted ${to})`);
    let ended = null;
    const watch = async ms => { if (ended) return true; if (await until(to, ms) >= 0) ended = since(); return !!ended; };
    const nudge = async () => {
      for (const [what, act] of [["mouse move", () => page.mouse.move(400, 300, { steps: 5 })], ["key Shift", () => page.keyboard.press("Shift")], ["key Escape", () => page.keyboard.press("Escape")]]) {
        if (ended) return;
        const at = since(); await act(); note(`  ${what} at ${at} s: ${await watch(5000) ? `ended at ${ended} s` : "no effect"}`);
      }
    };
    if (process.env.BAND) {
      const before = JSON.stringify(await s.snap());
      const band = () => page.evaluate(() => [...document.querySelectorAll("[data-semio-command-stall],[data-semio-command-restart]")].map(e => e.innerText.replace(/\s+/g, " ")).join(" | ") || (document.body.innerText.match(/[^\n]*(has not answered|Cancel command|Keep waiting)[^\n]*/)?.[0] ?? "no band"));
      for (const at of [10, 25]) { await sleep(at * 1000 - (Date.now() - pressed)); note(`  band at ${since()} s: ${await band()}`); await page.screenshot({ path: `${out}/undo-hang-band-${at}s.png` }); }
      const restart = page.getByRole("button", { name: /^(Restart|Neu starten)$/ }).first();
      if (!await restart.count()) note("  no Restart button");
      else {
        let loaded = false; page.once("load", () => (loaded = true));
        await restart.click(); await sleep(3000);
        await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 200000 }).catch(() => {}); await sleep(8000);
        const after = JSON.stringify(await s.snap().catch(() => []));
        note(`  Restart pressed: reloaded ${loaded}; document as before the key: ${after === before} (objects ${JSON.parse(before).length} → ${JSON.parse(after).length}) | said: ${(await s.said()).replace(/Loading[^|]*\|?/g, "").slice(0, 200)}`);
        await s.click(680, 250); const n = await count(); await page.keyboard.press("Meta+z"); note(`  undo after the restart works: ${await until(n - 1, 8000) >= 0 || await count() !== n}`);
        await page.screenshot({ path: `${out}/undo-hang-after-restart.png` });
      }
      hangs = 3;
      break;
    }
    if (hangs === 1) {
      const t0 = Date.now(), recording = profile(5000);
      await watch(5200);
      const events = await recording;
      writeFileSync(`${out}/undo-hang-trace.json`, JSON.stringify(events));
      const summary = summarise(events, Date.now() - t0);
      writeFileSync(`${out}/undo-hang-profile.txt`, summary + "\n");
      note(summary.split("\n").slice(0, 1).join(""));
      await watch(180000);
      note(ended ? `  untouched: ended by itself ${ended} s after the key` : `  untouched: STILL hanging after ${since()} s`);
      await nudge();
    } else {
      await watch(2000);
      if (ended) note(`  ended by itself at ${ended} s, before a mouse move was tried`);
      await nudge();
      if (!ended) { await watch(180000); note(ended ? `  ended at ${ended} s` : `  still hanging after ${since()} s`); }
    }
    const window = lines.filter(([at]) => at >= pressed - 20000);
    writeFileSync(`${out}/undo-hang-console-${hangs}.txt`, window.map(([at, type, text]) => `${((at - pressed) / 1000).toFixed(2)} ${type} ${text}`).join("\n") + "\n");
    note(`  console lines ${window.length}; silent turns / stalled: ${window.filter(([, , t]) => /silent turns|stalled/.test(t)).slice(-4).map(([at, , t]) => `${((at - pressed) / 1000).toFixed(1)} s ${t.slice(0, 200)}`).join(" | ") || "none"}`);
    if (!ended) { note("  giving up: the hang did not end"); hangs = 3; }
    else steps++;
  }
  if (!undone && hangs === 0) break;
}
note(`\n${steps} effective steps, ${hangs} hangs`);
await close();
