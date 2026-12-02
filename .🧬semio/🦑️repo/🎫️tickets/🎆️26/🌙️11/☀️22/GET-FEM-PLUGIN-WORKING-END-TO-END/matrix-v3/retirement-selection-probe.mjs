import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeGuestTrace } from "./guest-trace.mjs";
const scenario = process.argv[2] ?? "control";
if (!["control", "single", "edit", "settled"].includes(scenario)) throw new Error(`Unknown selection scenario ${scenario}`);
const app = { ...APPS["2d"], url: process.argv[3] ?? APPS["2d"].url };
const browser = await chromium.launch({ headless: true });
const out = fileURLToPath(new URL("../🗑️generated/selection-probe/", import.meta.url));
const x = new Ctx(app, browser, { out, shots: out });
const tracing = process.env.FEM_GUEST_TRACE === "1";
try {
  await x.init();
  await x.boot(300000);
  if (scenario !== "control") {
    const edits = [["Start", "n1"], ["End", "n2"]];
    for (const [field, value] of scenario === "single" ? edits.slice(0, 1) : edits) {
      const edit = await x.editField(app.rows.element, field, { keys: ["element." + field.toLowerCase()], value, group: "Elements" });
      console.log("edit", field, JSON.stringify(edit));
      if (!edit.pass) throw new Error(`${field} did not change to ${value}`);
      if (scenario === "settled") {
        const pending = await x.until(async () => app.pending.test(await x.caption()), 30000, 300);
        const settled = await x.solved(120000);
        console.log("analysis", JSON.stringify({ pending, settled, caption: await x.caption() }));
        if (pending < 0 || settled < 0) throw new Error(`The analysis did not restart and settle after editing ${field}`);
      }
    }
  }
  await x.expandGroup("Materials");
  const row = await x.findRow(app.rows.material);
  await row.scrollIntoViewIfNeeded();
  console.log("row-before", await row.evaluate(e => e.outerHTML.slice(0, 3000)));
  console.log("selection-before", JSON.stringify(await x.selection()), "inspector-before", (await x.insp()).slice(0, 200));
  await row.click({ timeout: 8000 });
  let published = false;
  for (let i = 0; i < 20; i++) {
    await x.page.waitForTimeout(3000);
    const selection = await x.selection();
    const selected = await row.getAttribute("aria-selected") === "true";
    console.log("observation", i, JSON.stringify({ selection, caption: await x.caption(), selected, focused: await row.getAttribute("tabindex") === "0" }));
    published = selected && selection.id === "steel";
    if (published) break;
  }
  console.log("logs", JSON.stringify(x.logs.filter(l => !/vite|HMR|DevTools/i.test(l.text)).slice(-100)));
  const admission = new Set(x.logs.filter(l => l.text.includes("[FEM2D-ADMIT ")).map(l => l.text.replace(/^\[worker\] /, "")));
  for (const entry of admission) console.log("admission", entry);
  if (tracing) {
    const tracePath = join(out, `guest-trace-${scenario}-${process.pid}.json`);
    await writeGuestTrace(x.page, tracePath);
    console.log("trace", tracePath);
  }
  if (scenario === "edit" && published) {
    const settled = await x.solved(150000);
    console.log("analysis-after-selection", JSON.stringify({ settled, caption: await x.caption() }));
    if (settled < 0) process.exitCode = 1;
  }
  const selectionTraces = x.logs.filter(entry => entry.text.includes("[TRACE-SEL]")).length;
  console.log("unconditional-selection-traces", selectionTraces);
  if (selectionTraces > 0) process.exitCode = 1;
  if (!published) process.exitCode = 1;
} finally { await browser.close(); }
