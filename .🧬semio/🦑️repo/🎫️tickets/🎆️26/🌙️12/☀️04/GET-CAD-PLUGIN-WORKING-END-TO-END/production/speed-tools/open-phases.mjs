// usage: node open-phases.mjs <saved profile> <server host:port> <runs> [origin=127.0.0.1:8793]
// Opens a saved document and times what the page can see of the load: the opening display's phases and record counter, the
// guest's turns as the page's workers post and receive them, and the first frame with the objects. Works on a clone.
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { execSync } from "node:child_process";
import { writeFileSync } from "node:fs";
const [profile, server, runs = "1", origin = "127.0.0.1:8793"] = process.argv.slice(2);
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const init = () => {
  const log = (window.__open = { phases: [], turns: [], objects: [], long: 0 });
  const wrap = (W) => class extends W {
    constructor(u, o) {
      super(u, o);
      this.__sent = new Map();
      this.addEventListener("message", (e) => { const d = e.data; if (d?.kind !== "result") return; const at = this.__sent.get(d.requestId); if (at) { log.turns.push([at[0], performance.now(), at[1], d.value?.status?.tag ?? ""]); this.__sent.delete(d.requestId); } });
    }
    postMessage(m, t) {
      if (m?.kind === "turn") this.__sent.set(m.requestId, [performance.now(), Object.values(m.events ?? {}).map((x) => x.kind).join(",") || (m.commandPage ? "command" : "continue")]);
      return super.postMessage(m, t);
    }
  };
  window.Worker = wrap(window.Worker);
  let last = "";
  setInterval(() => {
    const gate = document.querySelector("[data-semio-document-opening]");
    const picture = document.querySelector("[data-semio-last-picture]");
    if (picture && log.picture === undefined && picture.querySelector(".semio-world-3d-host[data-instances-json]")) log.picture = performance.now();
    const text = gate ? gate.querySelector("p")?.textContent ?? gate.getAttribute("data-semio-document-opening") : picture ? "picture" : "-";
    if (text !== last) { last = text; log.phases.push([performance.now(), text]); }
    const host = [...document.querySelectorAll("#cad-play-shape .semio-world-3d-host[data-instances-json]")].find((h)=>!h.closest("[data-semio-last-picture]"));
    const n = host ? JSON.parse(host.dataset.instancesJson ?? "[]").length : -1;
    if (log.objects.at(-1)?.[1] !== n) log.objects.push([performance.now(), n]);
  }, 20);
  new PerformanceObserver((l) => { for (const e of l.getEntries()) log.long += e.duration; }).observe({ type: "longtask" });
};
for (let run = 0; run < Number(runs); run++) {
  execSync(`rm -rf run-profile; cp -cR '${profile}' run-profile; rm -rf run-profile/Default/Cache 'run-profile/Default/Code Cache' run-profile/Singleton*`);
  const load = execSync("sysctl -n vm.loadavg").toString().trim();
  const context = await chromium.launchPersistentContext("./run-profile", { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist", `--host-resolver-rules=MAP ${origin} ${server}`] });
  const page = context.pages()[0] ?? (await context.newPage());
  await page.addInitScript(init);
  page.on("pageerror", (e) => console.log("pageerror", e.message));
  await page.goto(`http://${origin}/`);
  if (process.env.REOPEN) {
    await page.waitForFunction(() => window.__open.objects.at(-1)?.[1] > 30 && !document.querySelector("[data-semio-document-opening], [data-semio-last-picture]"), null, { timeout: 300000 });
    await sleep(15000);
    await page.reload();
  }
  let seen = -2, stable = Date.now();
  const started = Date.now();
  for (;;) {
    await sleep(500);
    const state = await page.evaluate(() => ({ n: window.__open.objects.at(-1)?.[1] ?? -1, open: !!document.querySelector("[data-semio-document-opening], [data-semio-last-picture]") }));
    if (state.n !== seen || state.open) { seen = state.n; stable = Date.now(); }
    if (seen > 30 && !state.open && Date.now() - stable > 4000) break;
    if (Date.now() - started > 180000) break;
  }
  const log = await page.evaluate(() => window.__open);
  writeFileSync(`run-${seen}-${run}.json`, JSON.stringify({ load, ...log }));
  const at = (ms) => (ms === undefined ? "-" : (ms / 1000).toFixed(2));
  const opening = log.phases.filter(([, t]) => t !== "-");
  const gateFrom = opening[0]?.[0], gateTo = log.phases.find(([t, text]) => text === "-" && t > (gateFrom ?? Infinity))?.[0];
  const firstPhase = (match) => opening.find(([, t]) => match.test(t))?.[0];
  const full = log.objects.find(([, n]) => n === seen)?.[0];
  const busy = (from, to) => log.turns.filter(([a]) => a >= from && a < to).reduce((s, [a, b]) => s + b - a, 0);
  const count = (from, to) => log.turns.filter(([a]) => a >= from && a < to).length;
  const rebuilding = firstPhase(/Rebuild/), drawing = firstPhase(/Drawing/);
  console.log(`run ${run} load ${load} objects ${seen}: gate ${at(gateFrom)} | rebuilding ${at(rebuilding)} | drawing ${at(drawing)} | gate gone ${at(gateTo)} | picture ${at(log.picture)} | all objects (real windows) ${at(full)} s`);
  for (const [name, from, to] of [["boot", 0, gateFrom], ["reading", gateFrom, rebuilding], ["rebuilding", rebuilding, drawing ?? gateTo], ["drawing", drawing, gateTo], ["after gate", gateTo, full]]) {
    if (from === undefined || to === undefined || to <= from) continue;
    console.log(`  ${name.padEnd(11)} ${at(to - from)} s, turns ${count(from, to)}, in turns ${at(busy(from, to))} s`);
  }
  const kinds = {};
  for (const [a, b, kind] of log.turns) { const k = (kinds[kind] ??= [0, 0, 0]); k[0]++; k[1] += b - a; k[2] = Math.max(k[2], b - a); }
  console.log("  turns by kind:", Object.entries(kinds).sort((a, b) => b[1][1] - a[1][1]).slice(0, 6).map(([k, [n, ms, max]]) => `${k} ×${n} ${(ms / 1000).toFixed(2)} s (max ${max.toFixed(0)} ms)`).join("; "));
  console.log("  counter:", opening.filter((_, i) => i % Math.ceil(opening.length / 12) === 0).map(([t, text]) => `${at(t)} ${text}`).join(" | "));
  await context.close();
}
execSync("rm -rf run-profile");
