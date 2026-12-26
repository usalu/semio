// CPU profile of the guest's worker while a saved document opens: self and inclusive time by function, the callers of the
// heaviest, and the same for every turn longer than LONG_MS. Function names need a guest built with names.
// usage: node open-profile.mjs <saved profile> <server host:port> [origin=127.0.0.1:8793]     record and summarise
//        node open-profile.mjs --read <trace.json>                                              summarise a recorded trace
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
const LONG_MS = 500, TOP = 30, CALLERS = 12;
const [first, second, origin = "127.0.0.1:8793"] = process.argv.slice(2);
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

async function record(profile, server) {
  execSync(`rm -rf run-profile; cp -cR '${profile}' run-profile; rm -rf run-profile/Default/Cache 'run-profile/Default/Code Cache' run-profile/Singleton*`);
  const context = await chromium.launchPersistentContext("./run-profile", { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist", `--host-resolver-rules=MAP ${origin} ${server}`] });
  const page = context.pages()[0] ?? (await context.newPage());
  await page.addInitScript(() => {
    const wrap = (W) => class extends W {
      constructor(u, o) {
        super(u, o);
        this.__kinds = new Map();
        this.addEventListener("message", (e) => { const kind = e.data?.kind === "result" ? this.__kinds.get(e.data.requestId) : undefined; if (kind) { performance.mark(`turn-end ${e.data.requestId} ${kind}`); this.__kinds.delete(e.data.requestId); } });
      }
      postMessage(m, t) {
        if (m?.kind === "turn") {
          const kind = Object.values(m.events ?? {}).map((x) => x.kind).join(",") || (m.commandPage ? "command" : "continue");
          this.__kinds.set(m.requestId, kind);
          performance.mark(`turn-start ${m.requestId} ${kind}`);
        }
        return super.postMessage(m, t);
      }
    };
    window.Worker = wrap(window.Worker);
  });
  const session = await context.newCDPSession(page);
  const events = [];
  session.on("Tracing.dataCollected", (data) => events.push(...data.value));
  await session.send("Tracing.start", { traceConfig: { includedCategories: ["blink.user_timing", "disabled-by-default-v8.cpu_profiler", "v8.execute"] }, transferMode: "ReportEvents" });
  await page.goto(`http://${origin}/`);
  await page.waitForSelector("[data-semio-document-opening]", { timeout: 60_000 });
  await page.waitForFunction(() => { const gate = document.querySelector("[data-semio-document-opening]"); return !gate || gate.getAttribute("data-semio-document-opening") === "failed"; }, null, { timeout: 300_000, polling: 500 });
  await sleep(3_000);
  const done = new Promise((resolve) => session.once("Tracing.tracingComplete", resolve));
  await session.send("Tracing.end");
  await done;
  await context.close();
  execSync("rm -rf run-profile");
  writeFileSync("open-trace.json", JSON.stringify(events));
  return events;
}

function summarise(events) {
  const profiles = new Map();
  for (const event of events) {
    if (event.name !== "Profile" && event.name !== "ProfileChunk") continue;
    const key = `${event.pid} ${event.id}`;
    const profile = profiles.get(key) ?? profiles.set(key, { nodes: new Map(), samples: [], at: 0 }).get(key);
    const data = event.args.data;
    if (event.name === "Profile") profile.at = data.startTime;
    for (const node of data.cpuProfile?.nodes ?? []) profile.nodes.set(node.id, { name: node.callFrame.functionName || `${(node.callFrame.url ?? "").split("/").pop()}:${node.callFrame.lineNumber}`, parent: node.parent });
    for (const [index, id] of (data.cpuProfile?.samples ?? []).entries()) {
      profile.at += data.timeDeltas[index];
      profile.samples.push([profile.at, id, data.timeDeltas[index] / 1000]);
    }
  }
  const resting = new Set(["(idle)", "(program)", "(root)"]);
  const busy = (profile) => profile.samples.reduce((sum, [, id, ms]) => sum + (resting.has(profile.nodes.get(id)?.name) ? 0 : ms), 0);
  const guest = [...profiles.values()].sort((a, b) => busy(b) - busy(a))[0];
  if (!guest) throw new Error("the trace holds no CPU profile");
  const stacks = new Map();
  const stack = (id) => {
    let names = stacks.get(id);
    if (!names) {
      names = [];
      for (let node = guest.nodes.get(id); node; node = guest.nodes.get(node.parent)) names.push(node.name);
      stacks.set(id, names);
    }
    return names;
  };
  const report = (title, samples) => {
    const self = new Map(), total = new Map(), callers = new Map();
    let all = 0;
    for (const [, id, ms] of samples) {
      const names = stack(id);
      if (!names.length || resting.has(names[0])) continue;
      all += ms;
      self.set(names[0], (self.get(names[0]) ?? 0) + ms);
      for (const name of new Set(names)) total.set(name, (total.get(name) ?? 0) + ms);
      const by = callers.get(names[0]) ?? callers.set(names[0], new Map()).get(names[0]);
      const chain = names.slice(1, 4).join(" < ");
      by.set(chain, (by.get(chain) ?? 0) + ms);
    }
    const top = (map, count) => [...map].sort((a, b) => b[1] - a[1]).slice(0, count);
    console.log(`\n== ${title}: ${all.toFixed(0)} ms busy`);
    console.log("-- self");
    for (const [name, ms] of top(self, TOP)) console.log(`${ms.toFixed(0).padStart(7)} ms ${((100 * ms) / all).toFixed(1).padStart(5)} %  ${name.slice(0, 180)}`);
    console.log("-- inclusive");
    for (const [name, ms] of top(total, TOP)) console.log(`${ms.toFixed(0).padStart(7)} ms ${((100 * ms) / all).toFixed(1).padStart(5)} %  ${name.slice(0, 180)}`);
    console.log("-- callers of the heaviest");
    for (const [name] of top(self, CALLERS)) for (const [chain, ms] of top(callers.get(name), 2)) console.log(`${ms.toFixed(0).padStart(7)} ms  ${name.slice(0, 70)}  <  ${chain.slice(0, 220)}`);
  };
  report("whole opening, guest worker", guest.samples);
  const starts = new Map(), long = [];
  for (const event of events) {
    const mark = /^turn-(start|end) (\S+) (.*)$/.exec(event.name);
    if (!mark) continue;
    if (mark[1] === "start") starts.set(mark[2], event.ts);
    else if (starts.has(mark[2]) && (event.ts - starts.get(mark[2])) / 1000 >= LONG_MS) long.push([starts.get(mark[2]), event.ts, mark[3]]);
  }
  console.log(`\n${long.length} turns of ${LONG_MS} ms or more`);
  for (const [from, to, kind] of long.sort((a, b) => b[1] - b[0] - (a[1] - a[0])).slice(0, 4)) report(`turn ${kind}, ${((to - from) / 1000).toFixed(0)} ms`, guest.samples.filter(([at]) => at >= from && at <= to));
}

summarise(first === "--read" ? JSON.parse(readFileSync(second, "utf8")) : await record(first, second));
