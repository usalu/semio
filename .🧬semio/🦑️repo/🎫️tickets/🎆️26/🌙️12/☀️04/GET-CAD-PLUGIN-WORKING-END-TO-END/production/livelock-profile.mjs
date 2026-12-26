/** 🔁️ Undoes and redoes until the editor stops answering, then records the guest worker's CPU for a few seconds, so the
 * loop it is caught in is named (needs a guest with names). usage: livelock-profile.mjs <url> <out trace.json> */
import { close, session, shape, sleep } from "./checks-lib.mjs";
import { writeFileSync } from "node:fs";
const [url, out = "livelock-trace.json"] = process.argv.slice(2);
const s = await session(url), { page } = s, said = [];
page.on("console", (m) => { if (["error", "warning"].includes(m.type())) said.push(m.text().slice(0, 1500)); });
const count = () => page.evaluate((sel) => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape);
const until = async (n, ms = 9000) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(40)) if ((await count()) === n) return true; return false; };
await s.open();
let steps = 0, dead = 0;
for (let i = 0; i < 10; i++) { const n = await count(); await s.box(60 + ((i * 37) % 170), 310 + (i % 3) * 12); if (await until(n + 1)) steps++; }
await page.mouse.click(680, 250);
await sleep(300);
while (steps < 700 && dead < 3) {
  const n = await count();
  await page.keyboard.press("Meta+z");
  if (!(await until(n - 1, 5000))) { dead++; continue; }
  dead = 0; steps++;
  await page.keyboard.press("Meta+Shift+z");
  if (await until(n, 5000)) steps++; else dead++;
  if (steps % 50 < 2) console.log("steps", steps);
}
console.log(dead >= 3 ? `stuck at ${steps} steps` : `not stuck up to ${steps} steps`);
console.log(said.slice(-3).join("\n").slice(0, 3000));
const cdp = await s.context.newCDPSession(page), events = [];
cdp.on("Tracing.dataCollected", (data) => events.push(...data.value));
await cdp.send("Tracing.start", { traceConfig: { includedCategories: ["disabled-by-default-v8.cpu_profiler", "v8.execute"] }, transferMode: "ReportEvents" });
await sleep(6000);
const done = new Promise((resolve) => cdp.once("Tracing.tracingComplete", resolve));
await cdp.send("Tracing.end");
await done;
writeFileSync(out, JSON.stringify(events));
await close();
