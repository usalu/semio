import { runSteps, session } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore");
  try {
    await pane.open(join(import.meta.dir, "🗑️generated/fixtures/ann-doc.pdf"));
    await pane.page.waitForTimeout(2500);
    const tryS = async (label: string) => { const t = Date.now(); const r = await pane.save(`probe-${label}.pdf`).then(x => x.bytes.byteLength, e => `FAIL ${String(e).slice(0, 60)}`); console.log(label, r, Date.now() - t, "ms"); };
    const state = () => pane.page.evaluate(() => ["undo", "redo"].map(id => { const e = document.querySelector(`[id="action.${id}"]`) as HTMLButtonElement | null; return `${id}:${e?.disabled}|${e?.getAttribute("aria-disabled")}`; }).join(" "));
    console.log("fresh", await state());
    await pane.press("undo"); await pane.page.waitForTimeout(1000);
    await pane.press("undo"); await pane.page.waitForTimeout(1500);
    console.log("after 2 empty undos", await state());
    await tryS("after-empty-undo");
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
