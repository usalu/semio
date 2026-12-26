// The law of 47b over the real guest: a click that arrives while the idle preparation of the first undo runs waits for at
// most one slice, and the preparation ends. Measured from the page: the turns the page posts to the guest's worker.
// usage: node idle-warm-law.mjs <saved profile> <server host:port> [origin=127.0.0.1:8793]   exit 0 = the law holds
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { execSync } from "node:child_process";
const [profile, server, origin = "127.0.0.1:8793"] = process.argv.slice(2);
const SLICE_TURN_MS = 50, WAIT_MS = 100;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const init = () => {
  const BASE = 18446744069414584320n;
  const log = (window.__warm = { turns: [] });
  const idle = (value, depth = 0) => (typeof value === "bigint" ? value >= BASE : typeof value === "object" && value !== null && depth < 4 && Object.values(value).some((inner) => idle(inner, depth + 1)));
  const wrap = (W) => class extends W {
    constructor(u, o) {
      super(u, o);
      this.__open = new Map();
      this.addEventListener("message", (e) => {
        const turn = e.data?.kind === "result" ? this.__open.get(e.data.requestId) : undefined;
        if (!turn) return;
        this.__open.delete(e.data.requestId);
        turn.done = performance.now();
        turn.status = e.data.value?.status?.tag ?? "";
        turn.ingress = e.data.value?.commandIngress?.tag ?? "";
      });
    }
    postMessage(m, t) {
      if (m?.kind === "turn") {
        const events = Object.values(m.events ?? {});
        const turn = { posted: performance.now(), idle: events.some((x) => x.kind === "timer" && idle(x)), command: !!m.commandPage };
        this.__open.set(m.requestId, turn);
        log.turns.push(turn);
      }
      return super.postMessage(m, t);
    }
  };
  window.Worker = wrap(window.Worker);
};
execSync(`rm -rf run-profile; cp -cR '${profile}' run-profile; rm -rf run-profile/Default/Cache 'run-profile/Default/Code Cache' run-profile/Singleton*`);
const context = await chromium.launchPersistentContext("./run-profile", { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist", `--host-resolver-rules=MAP ${origin} ${server}`] });
const page = context.pages()[0] ?? (await context.newPage());
await page.addInitScript(init);
await page.goto(`http://${origin}/`);
await page.waitForFunction(() => window.__warm.turns.length > 20 && !document.querySelector("[data-semio-document-opening]"), null, { timeout: 180_000, polling: 5 });
const host = await page.locator("#cad-play-shape .semio-world-3d-host").boundingBox();
for (let i = 0; i < 200; i++) {
  await page.mouse.click(host.x + 40 + (i % 7) * 60, host.y + host.height - 60 - (i % 3) * 30);
  await sleep(23);
}
await sleep(5_000);
const quietFrom = await page.evaluate(() => performance.now());
await sleep(3_000);
const turns = await page.evaluate(() => window.__warm.turns);
await context.close();
execSync("rm -rf run-profile");
const slices = turns.filter((turn) => turn.idle);
const commands = turns.filter((turn) => turn.command && turn.done !== undefined);
const met = commands.filter((command) => slices.some((slice) => command.posted >= slice.posted && command.posted < (slice.done ?? Infinity)));
const longest = (list) => Math.max(0, ...list.map((turn) => (turn.done ?? Infinity) - turn.posted));
const overtaken = met.filter((command) => slices.some((slice) => slice.posted > command.posted && slice.posted < command.done));
const failures = [
  slices.length === 0 && "no idle preparation turn was seen",
  slices.some((slice) => slice.posted > quietFrom) && "the idle timers did not end",
  slices.some((slice) => slice.status === "more-work") && "a preparation turn asked for another turn",
  longest(slices) > SLICE_TURN_MS && `a preparation turn took ${longest(slices).toFixed(0)} ms`,
  met.length === 0 && slices.length > 0 && "no click met a preparation turn: nothing was proven",
  overtaken.length > 0 && `${overtaken.length} commands were overtaken by a further slice`,
  longest(met) > WAIT_MS && `a command that met a slice waited ${longest(met).toFixed(0)} ms`,
].filter(Boolean);
console.log(`slices ${slices.length}, longest ${longest(slices).toFixed(1)} ms; commands ${commands.length}, met a slice ${met.length}, longest of them ${longest(met).toFixed(1)} ms; load ${execSync("sysctl -n vm.loadavg").toString().trim()}`);
console.log(failures.length ? `FAIL: ${failures.join("; ")}` : "the law holds");
process.exit(failures.length ? 1 : 0);
