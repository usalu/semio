/** 🔬️ Traces fast typing on the served XLSX pane: logs every draft commit of the grid by instrumenting the served modules in flight. Usage: `bun probe-typing.ts [delayMs]` */
import { join } from "node:path";
import { session } from "../xlsx-window-model-harness.ts";

const delay = Number(process.argv[2] ?? 0);
const s = await session("en", "http://127.0.0.1:6272/", join(import.meta.dir, "../🗑️generated/pane/probe"));
const { page } = s;
const patch = async (pattern: RegExp, edits: readonly (readonly [RegExp, string])[]) => {
  await page.route((url) => pattern.test(decodeURIComponent(url.pathname)), async (route) => {
    const response = await route.fetch();
    let body = await response.text();
    for (const [at, insert] of edits) {
      if (!at.test(body)) console.log(`[probe] NO MATCH ${at}`);
      body = body.replace(at, () => insert);
    }
    await route.fulfill({ response, body });
  });
};
await patch(/cell-grid\/.*view\/.*\.tsx$/u, [
  [/const settle = \(answer\) => \{/u, `const settle = (answer) => { console.log("[probe] settle", answer, entry.text, "now", nodeId === undefined ? "" : store.getState().nodes.get(nodeId)?.component.publicationRevision, "sentAt", entry.sentAt);`],
  [/const drain = \(\) => \{/u, `const drain = () => { if (entries.head()) console.log("[probe] drain", entries.head().text, "edit", JSON.stringify(edit), "rev", packed?.editor?.children?.[0] === undefined ? "" : store.getState().nodes.get(packed.editor.children[0])?.component.publicationRevision, "written", entries.written);`],
  [/context\.onIntent\(/gu, `((i) => { console.log("[probe] intent", String(JSON.stringify(i, (k, v) => typeof v === "bigint" ? String(v) : v)).slice(0, 900)); return context.onIntent(i); })(`],
]);
page.on("console", (message) => { const text = message.text(); if (message.type() === "error" || text.startsWith("[probe]")) console.log(`${Date.now() % 100000} ${text.slice(0, 2500)}`); });
await s.boot();
const shown = () => page.evaluate(() => [...document.querySelectorAll("[data-table-row-index]")].slice(0, 9).map((row) => { const cell = row.querySelector('[role="gridcell"][data-table-column-index="0"]'); return cell?.querySelector("input")?.value ?? cell?.textContent ?? ""; }));
await page.locator('[data-table-row-index="0"] [role="gridcell"][data-table-column-index="0"]').click();
await page.waitForTimeout(1500);
for (const text of ["2.5", "4", "=A1+A2", "TRUE", "7", "8", "9", "10"]) {
  await page.keyboard.type(text);
  await page.keyboard.press("Enter");
  if (delay) await page.waitForTimeout(delay);
}
await page.waitForTimeout(8000);
console.log("[probe] cells", JSON.stringify(await shown()));
console.log("[probe] notices", JSON.stringify(await s.notices()));
await s.shot("typing");
await s.browser.close();
