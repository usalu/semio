// 🧾️ Unsafe cases by index with everything a verdict needs: edits, field values, check rows before/after and the inspection of the candidate rows: node site-unsafe-capture.mjs <url> <out.jsonl> <index …>
import { appendFileSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import("playwright");
const KEYS = { 9: /α_cr|second.order|§5\.2|beam-B1.*analysis/i, 10: /reliability index|§Table B2/i, 11: /40(\.0)? mm|§A1\.4/i, 15: /l\/d|depth|§7\.4|deflection/i, 17: /l\/d|slender|span.*depth/i, 18: /weld|effective width/i, 20: /joint-j1/i, 21: /tw-1/i, 22: /buckling|§6\.3/i, 24: /crack/i, 25: /§6\.2\.2\.4|§6\.2\.1\.[23]/i, 26: /deflection|§7\.2/i, 27: /perpendicular|§6\.1\.5/i, 28: /Johansen|§8\.2/i, 29: /eccentric|§7\.2/i, 32: /ewall-E1.*(embedment|§9\.7)|embedment vs|heave/i, 33: /footing-F1.*bearing|bearing.*footing-F1|§6\.5\.2/i, 34: /footing-F1.*bearing|bearing.*footing-F1|§6\.5\.2/i, 35: /regularity/i, 39: /purlin-1.*(bending|§6\.2\.5|6\.3\.3)|(§6\.2\.5|§6\.3\.3)/i, 40: /purlin-1/i, 42: /selection/i, 44: /accessor/i, 45: /identity|identif/i, 46: /unit/i };
const [url, out, ...indices] = process.argv.slice(2);
const harness = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "site-round-recheck.js"), "utf8");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
for (const index of indices.map(Number)) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 6000 }, locale: "en-US" }), page = await context.newPage();
  try {
    await page.goto(`${url}/#din4108`);
    await page.waitForTimeout(2000);
    await page.evaluate(harness);
    const made = await Promise.race([page.evaluate(index => window.round.unsafe([], index), index), new Promise((_, fail) => setTimeout(() => fail(Error("no result in 8 minutes")), 480000))]);
    const r = made.results[0];
    const marks = `${r.expected}`.match(/\d+\.\d+|\d+ %/g) ?? [], group = /— \d+ checks/;
    const had = new Set(r.had ?? []), changed = (r.after ?? []).filter(line => !had.has(line) && !group.test(line));
    const wanted = KEYS[index], keyed = wanted ? (r.after ?? []).filter(line => wanted.test(line) && !group.test(line)) : [];
    const candidates = keyed.length ? keyed.slice(0, 7) : [...new Set([...(r.shown ?? []), ...changed.filter(line => marks.some(mark => line.includes(mark))), ...changed.filter(line => line.startsWith("✗")), ...changed])].filter(line => !group.test(line)).slice(0, 4);
    const inspected = [];
    for (const line of candidates) {
      const found = await page.evaluate(async line => {
        const sleep = ms => new Promise(done => setTimeout(done, ms)), view = document.querySelector("iframe").contentDocument;
        const checks = view.querySelector('[data-surface-window-id$="-checks"]');
        const pane = [checks, ...checks.querySelectorAll("*")].find(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(view.defaultView.getComputedStyle(e).overflowY));
        const text = e => e.textContent.replace(/[▚▒┃░█]+/g, " ").replace(/\s+/g, " ");
        if (pane) pane.scrollTop = 0;
        for (let i = 0; i < 40; i++) {
          await sleep(400);
          const row = [...checks.querySelectorAll("[role=treeitem]")].find(e => text(e) === line);
          if (row) { row.scrollIntoView({ block: "center" }); (row.querySelector("[data-slot=tree-label]") ?? row).click(); await sleep(1800); return true; }
          if (!pane || pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 2) return false;
          pane.scrollTop += pane.clientHeight - 60;
        }
        return false;
      }, line);
      if (!found) continue;
      const body = () => page.evaluate(() => document.querySelector("iframe").contentDocument.body.innerText.replace(/[▚▒┃░█]+/g, " "));
      let shown = (await body()).match(/\nId\n[\s\S]{0,2500}?\nAnnex\n\S+[\s\S]{0,300}/)?.[0];
      if (!shown) {
        await page.frameLocator("iframe").getByText("Inspection", { exact: true }).first().click({ timeout: 5000 }).catch(() => {});
        await page.waitForTimeout(2500);
        shown = (await body()).match(/\nId\n[\s\S]{0,2500}?\nAnnex\n\S+[\s\S]{0,300}/)?.[0];
      }
      inspected.push({ line, inspection: shown?.replace(/\n+/g, " | ").split(" | Layer build-up")[0].slice(0, 1400) });
    }
    appendFileSync(out, JSON.stringify({ index, norm: r.norm, row: r.row, expected: r.expected, old: r.old, done: r.done, values: r.values, before: (r.before ?? []), after: r.after, changed: changed.slice(0, 10), inspected, faults: r.faults }) + "\n");
  } catch (error) {
    appendFileSync(out, JSON.stringify({ index, error: error.message.slice(0, 300) }) + "\n");
  }
  console.log(`case ${index} done`);
  await context.close().catch(() => {});
}
await browser.close();
