// 🔎️ One unsafe case on the served site, its check row in full before and after the edits: node site-unsafe-row-probe.mjs <url> <norm> <row id> <text of the row> [field path …]
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import("playwright");
const [url, norm, only, label, ...fields] = process.argv.slice(2);
const harness = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "site-round-recheck.js"), "utf8");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 2400 }, locale: "en-US" });
await page.goto(`${url}/#din4108`);
await page.waitForTimeout(2000);
await page.evaluate(harness);
const read = () => page.evaluate(async ({ label, fields }) => {
  const sleep = ms => new Promise(done => setTimeout(done, ms)), view = document.querySelector("iframe").contentDocument;
  const checks = () => view.querySelector('[data-surface-window-id$="-checks"]');
  const items = () => [...checks().querySelectorAll("[role=treeitem]")];
  const pane = [checks(), ...checks().querySelectorAll("*")].find(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(view.defaultView.getComputedStyle(e).overflowY));
  const text = e => e.textContent.replace(/[▚▒┃░█]+/g, " ").replace(/\s+/g, " ");
  if (pane) pane.scrollTop = 0;
  let row;
  for (let i = 0; i < 60; i++) {
    await sleep(600);
    row = items().find(e => text(e).includes(label));
    if (row || !pane || pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 2) break;
    pane.scrollTop += pane.clientHeight - 60;
  }
  if (!row) return { row: "not found" };
  (row.querySelector("[data-slot=tree-label]") ?? row).click(); await sleep(2500);
  row = items().find(e => text(e).includes(label));
  if (row.getAttribute("aria-expanded") === "false") { (row.querySelector("[data-slot=tree-gutter] button, [data-slot=collapsible-trigger], button") ?? row).click(); await sleep(3000); }
  row = items().find(e => text(e).includes(label));
  row.scrollIntoView({ block: "start" });
  await sleep(1500);
  const list = items(), at = list.findIndex(e => text(e).includes(label)), level = Number(list[at].getAttribute("aria-level")), below = [];
  for (const next of list.slice(at + 1)) { if (Number(next.getAttribute("aria-level")) <= level) break; below.push(text(next)); }
  const values = fields.map(path => { const node = [...view.querySelectorAll("[id]")].find(e => e.id.endsWith(path)); return `${path} = ${node ? `${text(node)} [${node.querySelector("input")?.value ?? node.querySelector("[role=combobox]")?.textContent ?? "-"}]` : "row not drawn"}`; });
  const said = [...new Set([...view.querySelectorAll("[role=treeitem], p, [data-slot=window-body] [title]")].map(e => `${text(e)} ${e.getAttribute("title") ?? ""}`).filter(line => /Explanation|adjacent space|Remedy|air speed/i.test(line)).map(line => line.slice(0, 700)))].slice(0, 12);
  const expanded = list[at].getAttribute("aria-expanded"), select = [...view.querySelectorAll("[id]")].find(e => e.id.endsWith(fields[0]))?.querySelector("[role=combobox]");
  let options = null;
  if (select) { for (const kind of ["pointerdown", "pointerup", "click"]) select.dispatchEvent(new (kind === "click" ? view.defaultView.MouseEvent : view.defaultView.PointerEvent)(kind, { bubbles: true, button: 0, pointerType: "mouse" })); await sleep(1500); options = [...view.querySelectorAll("[role=option]")].map(text); }
  const node = list[at], html = node.outerHTML.replace(/ class="[^"]*"/g, "").replace(/<svg.*?<\/svg>/g, "").slice(0, 2500), shown = view.body.textContent.match(/.{0,40}(Explanation|DR =|adjacent).{0,300}/g)?.slice(0, 6);
  return { html, shown, row: text(list[at]), expanded, below, values, options, said };
}, { label, fields });
const result = await page.evaluate(([norm, only]) => window.round.unsafe([norm], only), [norm, only]);
for (const r of result.results) console.log(JSON.stringify({ row: r.row, done: r.done, before: r.before, shown: r.shown, faults: r.faults }, null, 1));
console.log("AFTER", JSON.stringify(await read(), null, 1));
const frame = page.frameLocator("iframe"), target = frame.locator('[data-surface-window-id$="-checks"] [role=treeitem]').filter({ hasText: label }).first();
for (const act of ["dblclick", "press"]) {
  await (act === "press" ? target.press("Enter") : target.dblclick({ position: { x: 200, y: 10 } })).catch(error => console.log(act, error.message));
  await page.waitForTimeout(2500);
}
console.log("WINDOWS", JSON.stringify(await page.evaluate(() => [...document.querySelector("iframe").contentDocument.querySelectorAll("[data-surface-window-id]")].map(w => `${w.dataset.surfaceWindowId}: ${[...w.querySelectorAll("[role=treeitem], [data-slot=tree-section-row], p")].map(e => e.textContent).filter(t => /DR\b|Draught|air speed|adjacent|R_min|Explanation|Remedy|Minimum thermal/i.test(t)).map(t => t.slice(0, 500)).slice(0, 10).join(" ¦ ")}`)), null, 1));
await target.click({ position: { x: 200, y: 10 } }).catch(error => console.log(error.message));
await frame.getByText("Inspection", { exact: true }).first().click().catch(error => console.log("inspection", error.message));
await page.waitForTimeout(4000);
console.log("INSPECTION", JSON.stringify(await page.evaluate(() => { const body = document.querySelector("iframe").contentDocument.body.innerText.replace(/[▚▒┃░█·]{3,}/g, " "); return [...body.matchAll(/(Explanation|Remedy|Status|DR\b|adjacent space|R_min|Computed|Limit)/g)].slice(0, 14).map(m => body.slice(m.index, m.index + 260).replace(/\n+/g, " | ")); }), null, 1));
await page.screenshot({ path: join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", `row-${norm}.png`) });
await browser.close();
