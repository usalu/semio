import {session, matrix} from "./e2e-harness.ts";
import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
try {
  await s.boot();
  await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
  await s.page.waitForTimeout(3000);
  await s.page.click('[id="framework.category.command"]');
  await s.page.waitForTimeout(2500);
  await s.shot("command");
  console.log("IDS", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[id^="command."],[id^="action."]')].map(e => e.id).slice(0, 80))));
  await s.page.keyboard.press("Escape");
  await s.page.keyboard.press("Meta+p");
  await s.page.waitForTimeout(1000);
  await s.page.locator("[role='dialog'] [data-slot='command-input']").first().fill("Open File");
  await s.page.waitForTimeout(1500);
  console.log("PAL", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[data-slot="command-item"]')].map(e => e.getAttribute("data-command-item-id") + "|" + (e as HTMLElement).innerText.slice(0, 40)))));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
