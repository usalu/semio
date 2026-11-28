import { runSteps, session, unfoldActionsRail } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const content = join(import.meta.dir, "🗑️generated/fixtures/content.pdf");
const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));
const only = process.env.ONLY?.split(",");
const allCases: [string, Record<string, string>][] = [
  ["insert-text", { page: "99", x: "72", y: "600", text: "X", height: "14" }],
  ["insert-text", { page: "1", x: "", y: "600", text: "X", height: "14" }],
  ["insert-rectangle", { page: "99", x: "1", y: "1", width: "10", height: "10", red: "0", green: "0", blue: "0" }],
  ["insert-line", { page: "99", x: "1", y: "1", width: "10", height: "10", red: "0", green: "0", blue: "0" }],
  ["set-text", { page: "1", object: "p0:t9", text: "x" }],
  ["move", { page: "1", object: "p0:t9", x: "1", y: "1" }],
  ["resize", { page: "1", object: "p0:v9", x: "1", y: "1", width: "5", height: "5" }],
  ["delete", { page: "1", object: "p0:v9" }],
  ["set-fill", { page: "1", object: "p0:i0", red: "1", green: "0", blue: "0" }],
  ["set-stroke", { page: "1", object: "p0:t0", width: "1", red: "1", green: "0", blue: "0" }],
  ["set-font", { page: "1", object: "p0:t0", text: "NoSuchFont" }],
  ["set-font-size", { page: "1", object: "p0:v0", size: "12" }],
  ["set-image", { page: "1", object: "p0:i0", text: "1,2,3", width: "2", height: "2" }],
  ["insert-page", { page: "99", width: "100", height: "100" }],
  ["remove-page", { page: "99" }],
  ["move-page", { page: "1", x: "99" }],
  ["set-page-size", { page: "99", width: "100", height: "100" }],
  ["set-page-rotation", { page: "1", x: "45" }],
  ["set-page-box", { page: "1", text: "bogus", x: "0", y: "0", width: "10", height: "10" }],
  ["set-page-user-unit", { page: "99", x: "2" }],
  ["set-page-label", { page: "1", text: "bogusStyle", extra: "", x: "1" }],
  ["set-page-transition", { page: "99", text: "Fade", extra: "", x: "1" }],
  ["set-page-extra", { page: "1", object: "bogus.key", text: "1", extra: "x" }],
  ["replace-page", { page: "99", payload: "", extra: "", width: "100", height: "100" }],
  ["replace-page-pick", { page: "99", extra: "" }],
  ["merge-pick", { page: "99", extra: "" }],
  ["merge-document", { page: "1", payload: "bm90IGEgcGRm", extra: "" }],
  ["extract-pages", { extra: "99" }],
];
const cases = allCases.filter(([id]) => only === undefined || only.includes(id));
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore9");
  try {
    await pane.open(content);
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    await pane.page.evaluate(() => {
      const log: string[] = [];
      Object.defineProperty(window, "__sweepNotices", { value: log });
      const known = new WeakMap<Element, string>();
      new MutationObserver(() => { for (const element of document.querySelectorAll("[data-semio-transient-notice]")) { const line = `${element.getAttribute("data-notice-code") ?? ""}|${element.getAttribute("role")}|${(element.firstChild?.textContent ?? element.textContent ?? "").trim()}`; if (known.get(element) !== line) { known.set(element, line); log.push(line); } } }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
    });
    for (const [id, args] of cases) {
      const before = await pane.page.evaluate(() => (window as unknown as { __sweepNotices: string[] }).__sweepNotices.length);
      for (const deadline = Date.now() + 15_000; Date.now() < deadline && (await pane.page.locator("[data-semio-transient-notice]").count()) > 0; await sleep(500));
      const run = await pane.act(id, args);
      await sleep(1200);
      const fresh = await pane.page.evaluate(n => (window as unknown as { __sweepNotices: string[] }).__sweepNotices.slice(n), before);
      console.log(id, JSON.stringify(args).slice(0, 60), "=>", fresh.join(" ## ") || "NO NOTICE", "| exec:", JSON.stringify(run.executeState), "form:", JSON.stringify(run.form).slice(0, 260));
    }
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
