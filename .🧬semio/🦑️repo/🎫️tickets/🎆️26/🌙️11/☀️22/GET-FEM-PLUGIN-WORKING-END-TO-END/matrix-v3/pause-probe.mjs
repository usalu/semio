/** 🛑️ Boots the app, waits for the stall, then pauses every worker through CDP and prints its call stack. */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { sleep } from "./lib.mjs";
const browser = await chromium.launch(); const ctx = await browser.newContext(); const page = await ctx.newPage();
const cdp = await ctx.newCDPSession(page);
const sessions = [];
cdp.on("Target.attachedToTarget", async ({ sessionId, targetInfo }) => { console.log("attached", targetInfo.type, targetInfo.url.slice(-60)); sessions.push({ sessionId, targetInfo }); });
await cdp.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
await page.goto(APPS[process.argv[2] ?? "2d"].url).catch(() => {});
await sleep(Number(process.argv[3] ?? 45000));
for (const s of sessions) { if (s.targetInfo.type === "worker") { try { await cdp.send("Performance.enable", {}, s.sessionId); const m = async () => Object.fromEntries((await cdp.send("Performance.getMetrics", {}, s.sessionId)).metrics.map(x => [x.name, x.value])); const a = await m(); await sleep(3000); const b = await m(); console.log("cpu", s.targetInfo.url.slice(-30), "thread", (b.ThreadTime - a.ThreadTime).toFixed(2), "task", (b.TaskDuration - a.TaskDuration).toFixed(2)); } catch (e) { console.log("metrics", String(e)); } }
  if (s.targetInfo.type !== "worker") continue;
  if (process.env.NOPAUSE) continue; const frames = [];
  const w = { send: (m, p) => cdp.send(m, p, s.sessionId) };
  try {
    const raw = await new Promise(async (res, rej) => {
      const t = setTimeout(() => rej(new Error("no pause in 8s")), 8000);
      const h = (ev, sid) => {};
      cdp.on("Debugger.paused", ev => { clearTimeout(t); res(ev); });
      await cdp.send("Debugger.enable", {}, s.sessionId);
      await cdp.send("Debugger.pause", {}, s.sessionId);
    });
    console.log("WORKER", s.targetInfo.url.slice(-50)); for (const f of raw.callFrames.slice(0, 25)) console.log("  ", f.functionName || "(anon)", f.url.slice(-40), f.location.lineNumber, f.location.columnNumber);
  } catch (e) { console.log("worker", s.targetInfo.url.slice(-50), String(e)); }
}
await browser.close();
