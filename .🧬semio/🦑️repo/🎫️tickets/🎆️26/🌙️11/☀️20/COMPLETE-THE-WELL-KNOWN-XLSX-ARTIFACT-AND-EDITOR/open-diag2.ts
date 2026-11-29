import {session} from "./e2e-harness.ts";
import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
const ids = () => s.page.evaluate(() => [...new Set([...document.querySelectorAll('[id^="action."]')].map(e => e.id + ((e as HTMLElement).offsetParent ? "" : "(hidden)")))]);
try {
  await s.boot();
  await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
  await s.page.waitForTimeout(5000);
  console.log("IDS1", JSON.stringify(await ids()));
  const sl = await s.page.evaluate(() => [...document.querySelectorAll("[id]")].map(e => e.id).filter(i => /utilit|transfer|engagement|panel\./i.test(i)).slice(0, 60));
  console.log("PANELS", JSON.stringify(sl));
  const btns = await s.page.evaluate(() => [...document.querySelectorAll("button,[role=button]")].map(b => (b as HTMLElement).innerText.trim().slice(0, 30) + "|" + b.id.slice(0, 60)).filter(x => x.length > 1).slice(0, 80));
  console.log("BTNS", JSON.stringify(btns));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
