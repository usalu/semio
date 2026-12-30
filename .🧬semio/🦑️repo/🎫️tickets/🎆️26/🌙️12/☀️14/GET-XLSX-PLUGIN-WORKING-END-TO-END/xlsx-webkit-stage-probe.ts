/** 🔬 Measures the boot-to-picker boundary for the exact served XLSX application. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { session } from "./xlsx-window-model-harness.ts";
import { rowCells, workbook } from "./xlsx-user-workbook.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";

const [url, receipt, out, mode, source = "-", role = "editor"] = process.argv.slice(2);
assert(url && receipt && out && (mode === "boot" || mode === "import"), "provide the URL, receipt, output and boot or import");
assert(role === "editor" || role === "viewer", "specify a supported application role");
mkdirSync(out, { recursive: true });
await verifyServedReceipt(url, receipt);
const s = await session("de", url, out);
if (process.env.XLSX_TRACE_RESIZE === "1") {
  await s.page.addInitScript(() => {
    const Native = window.ResizeObserver;
    const recent: { stack: string; targets: string[] }[] = [];
    window.ResizeObserver = class extends Native {
      constructor(callback: ResizeObserverCallback) {
        const stack = (new Error().stack ?? "").split("\n").slice(1, 5).join("\n");
        super((entries, observer) => {
          recent.push({ stack, targets: entries.map(({ target, contentRect }) => {
            const id = target.id || target.getAttribute("data-slot") || target.getAttribute("data-ui-node-key");
            return `${target.tagName}:${id ?? target.getAttribute("class")?.slice(0, 60)} ${contentRect.width}×${contentRect.height}`;
          }).slice(0, 5) });
          if (recent.length > 8) recent.shift();
          callback(entries, observer);
        });
      }
    };
    addEventListener("error", event => {
      if (event.message.includes("ResizeObserver")) for (const entry of recent) console.warn("resize-observer-trace " + JSON.stringify(entry));
    });
  });
}
const stages: { stage: string; at: string; facts: unknown }[] = [];
const record = (stage: string, facts: unknown) => {
  const entry = { stage, at: new Date().toISOString(), facts };
  stages.push(entry);
  console.log(JSON.stringify(entry));
};
const state = () => s.page.evaluate(() => ({
  viewport: [innerWidth, innerHeight, devicePixelRatio],
  host: document.querySelector("#semio-wgpu-accessibility") ? "wgpu" : document.querySelector("#os-root [data-slot], [data-slot='window'], [id='ui.menuBar.compact']") ? "dom" : "unknown",
  canvases: [...document.querySelectorAll("canvas")].map(canvas => ({
    id: canvas.id,
    pixels: [canvas.width, canvas.height],
    css: [canvas.clientWidth, canvas.clientHeight],
  })),
}));
s.page.on("filechooser", () => record("picker", s.page.url()));
s.page.on("crash", () => record("crash", s.faults));
let passed = false;
try {
  await s.boot();
  assert(s.verdicts.every(verdict => verdict.status === "pass"), "boot or locale failed");
  record("boot", await state());
  if (mode === "import") {
    const data = source === "-" ? workbook([{ name: "Daten", cells: rowCells([["Probe", 42]]) }]) : readFileSync(source);
    const opened = await s.openViaPicker(data, "Probe.xlsx", 1, "s.stdio.xlsx@ecma-376/transitional#editor");
    record("open", opened);
    assert(opened.opened.length > 0, "the picker did not open the workbook");
    if (role === "viewer") {
      const selector = s.page.locator('[id="playground.navbar.roles.viewer"]');
      await selector.click({ timeout: 15_000 });
      await selector.and(s.page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30_000 });
      record("viewer", await state());
    }
    const grid = source === "-" ? s.page.getByRole("grid", { name: /Daten/ }) : s.page.getByRole("grid");
    await grid.first().waitFor({ timeout: 30_000 });
    record("grid", await grid.first().getAttribute("aria-label"));
  }
  await s.page.waitForTimeout(15_000);
  record("settled", await state());
  passed = true;
} finally {
  await s.browser.close().catch(() => {});
  try {
    await verifyServedReceipt(url, receipt);
  } finally {
    await Bun.write(join(out, "stages.json"), JSON.stringify({ receiptSha256: receipt, mode, passed, stages, faults: s.faults }, null, 2) + "\n");
  }
}
