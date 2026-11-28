import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";

const out = join(import.meta.dir, "🗑️generated/e2e/probe-settings");
const s = await session("de", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const {page} = s;
const state = () => page.evaluate(() => ({open: [...document.querySelectorAll('[id^="framework.settings.driver"]')].filter(e => (e as HTMLElement).offsetParent !== null).length, buttons: [...document.querySelectorAll('[id="framework.settings"]')].map(e => { const r = (e as HTMLElement).getBoundingClientRect(); return `${e.tagName} ${Math.round(r.x)},${Math.round(r.y)} ${Math.round(r.width)}x${Math.round(r.height)} aria-pressed=${e.getAttribute("aria-pressed")} aria-expanded=${e.getAttribute("aria-expanded")} text=${(e.textContent ?? "").trim().slice(0, 20)}`; })}));
try {
  await s.boot();
  console.log("after boot", JSON.stringify(await state()));
  await matrix.clickUncovered(page, '[id="framework.settings"]').catch((e: unknown) => console.log("clickUncovered failed", String(e).slice(0, 200)));
  await page.waitForTimeout(1500);
  console.log("after clickUncovered", JSON.stringify(await state()));
  await page.locator('[id="framework.settings"]').first().click({force: true}).catch((e: unknown) => console.log("force click failed", String(e).slice(0, 200)));
  await page.waitForTimeout(1500);
  console.log("after force click", JSON.stringify(await state()));
  await page.keyboard.press("Escape"); await page.waitForTimeout(1000);
  console.log("after Escape", JSON.stringify(await state()));
  await s.shot("settings");
} finally { await s.browser.close(); }
