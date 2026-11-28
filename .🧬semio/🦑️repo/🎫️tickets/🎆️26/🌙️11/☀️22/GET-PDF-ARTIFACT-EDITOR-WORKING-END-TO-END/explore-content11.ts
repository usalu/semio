import { runSteps, session, unfoldActionsRail } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const content = join(import.meta.dir, "🗑️generated/fixtures/content.pdf");
const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore11");
  try {
    await pane.open(content);
    await sleep(3000);
    const box = await pane.page.evaluate(() => { const r = document.querySelector("canvas")!.getBoundingClientRect(); return [r.left, r.top]; });
    await pane.page.mouse.click(box[0] + 120, box[1] + 66);
    await sleep(2500);
    console.log("selected?", (await pane.page.locator('[id="window:pdf.object/pdf-object-text"]').count()) > 0);
    await unfoldActionsRail(pane.page);
    const rows = () => pane.page.evaluate(() => (document.body.innerText.match(/^(?:Text|Vector graphic|Image)[:\s].*$/gmu) ?? []).filter(l => !l.endsWith("…")));
    console.log("before", JSON.stringify(await rows()));
    const log = async (label: string) => { await sleep(3000); console.log(label, JSON.stringify(await rows()), "notices", JSON.stringify((await pane.notices()).slice(-2)), "alerts", JSON.stringify((await pane.alerts()).filter(a => !/Viewport|local only|Unsaved/.test(a)).slice(0, 3))); };
    await pane.press("copy"); await log("after copy");
    await pane.press("paste"); await log("after paste (opened form?)");
    const formInputs = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="action.paste."]')].map(e => e.id.slice(-40)));
    console.log("paste form", JSON.stringify(formInputs));
    await pane.press("cut"); await log("after cut");
    await pane.shot("explore11");
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
