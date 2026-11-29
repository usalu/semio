import {session} from "./e2e-harness.ts";
import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
try {
  await s.boot();
  await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
  await s.page.waitForTimeout(3000);
  await s.page.click('[id="framework.category.command"]');
  await s.page.waitForTimeout(2000);
  const cats = await s.page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])')].map(e => e.id));
  console.log("CATS", JSON.stringify(cats));
  for (const c of cats) {
    await s.page.evaluate(id => (document.getElementById(id) as HTMLElement)?.click(), c);
    await s.page.waitForTimeout(800);
    console.log("CAT", c, JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[id^="command."]')].map(e => e.id).filter(i => !i.startsWith("command.category."))))); 
  }
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
