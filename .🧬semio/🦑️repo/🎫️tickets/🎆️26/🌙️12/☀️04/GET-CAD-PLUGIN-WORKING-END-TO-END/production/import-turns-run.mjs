/** 🔁️ The guest turns of one OBJ import as the page's workers post and receive them: how many, of which kind, how long, per second.
 * usage: import-turns-run.mjs <url> [cases=1x100,100x100] (objects x boxes: 1x100 is one object of 100 boxes); TRACE=DIR also records the workers' CPU profile into DIR/import-<case>.json for
 * `speed-tools/open-profile.mjs --read` */
import { writeFileSync } from "node:fs";
import { close, session, sleep } from "./checks-lib.mjs";

const [url, cases = "1x100,100x100"] = process.argv.slice(2);
const file = (objects, boxes) => {
  const lines = [];
  for (let i = 0; i < boxes; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2, b = i * 8;
    if (objects > 1 || !i) lines.push(`o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
for (const name of cases.split(",")) {
  const [objects, boxes] = name.split("x").map(Number);
  const s = await session(url), { page } = s;
  try {
    await s.context.addInitScript(() => {
      const turns = (window.__turns = []);
      const Base = window.Worker;
      window.Worker = class extends Base {
        constructor(u, o) {
          super(u, o);
          this.__sent = new Map();
          this.addEventListener("message", e => { const d = e.data; if (d?.kind !== "result") return; const at = this.__sent.get(d.requestId); if (at) turns.push([at[0], performance.now(), at[1], d.value?.status?.tag ?? d.value?.status ?? "-"]); });
        }
        postMessage(m, t) {
          if (m?.kind === "turn") this.__sent.set(m.requestId, [performance.now(), Object.values(m.events ?? {}).map(x => x.kind).join(",") || (m.commandPage ? "command" : "continue")]);
          return super.postMessage(m, t);
        }
      };
    });
    await s.open();
    const before = await s.count(), buffer = file(objects, boxes);
    const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
    if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
    await search.fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
    const events = [], trace = process.env.TRACE ? await s.context.newCDPSession(page) : null;
    if (trace) {
      trace.on("Tracing.dataCollected", data => events.push(...data.value));
      await trace.send("Tracing.start", { traceConfig: { includedCategories: ["blink.user_timing", "disabled-by-default-v8.cpu_profiler", "v8.execute"] }, transferMode: "ReportEvents" });
    }
    const from = await page.evaluate(() => performance.now());
    await chooser.setFiles({ name: `${name}.obj`, mimeType: "model/obj", buffer });
    const whole = await s.until(l => l.length === before + (objects > 1 ? objects : 1), 400000);
    const { turns, to } = await page.evaluate(start => ({ turns: window.__turns.filter(t => t[0] >= start), to: performance.now() }), from);
    if (trace) {
      const done = new Promise(resolve => trace.once("Tracing.tracingComplete", resolve));
      await trace.send("Tracing.end"); await done;
      writeFileSync(`${process.env.TRACE}/import-${name}.json`, JSON.stringify(events));
    }
    const total = (to - from) / 1000, busy = turns.reduce((sum, t) => sum + t[1] - t[0], 0) / 1000;
    console.log(`${name} (${(buffer.length / 1024).toFixed(0)} KB): ${whole ? "arrived" : "not arrived"} after ${total.toFixed(1)} s; ${turns.length} turns, ${busy.toFixed(1)} s in turns`);
    const by = {};
    for (const [a, b, kind, tag] of turns) { const k = (by[`${kind}/${typeof tag === "string" ? tag : JSON.stringify(tag)}`] ??= []); k.push(b - a); }
    for (const [kind, list] of Object.entries(by).sort((a, b) => b[1].length - a[1].length).slice(0, 8)) {
      list.sort((a, b) => a - b);
      console.log(`   ${kind}: ${list.length} turns, median ${list[list.length >> 1].toFixed(1)} ms, p90 ${list[Math.floor(list.length * 0.9)].toFixed(1)} ms, max ${list.at(-1).toFixed(0)} ms, sum ${(list.reduce((s, v) => s + v, 0) / 1000).toFixed(1)} s`);
    }
    const starts = turns.map(t => t[0]).sort((a, b) => a - b);
    console.log(`   gap between turns: ${(starts.length > 1 ? (starts.at(-1) - starts[0]) / (starts.length - 1) : 0).toFixed(1)} ms mean start to start`);
  } catch (error) { console.log(`${name}: ${String(error).slice(0, 200)}`); }
  await s.close();
}
await close();
