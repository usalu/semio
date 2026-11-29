import {session} from "./e2e-harness.ts";
import {matrix} from "./e2e-harness.ts";
import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
try {
  await s.boot();
  await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
  await s.page.waitForTimeout(3000);
  console.log("UNFOLD", await matrix.unfoldActionsRail(s.page));
  await s.shot("unfolded");
  console.log("CHAIN", JSON.stringify(await s.page.evaluate(() => { const e = [...document.querySelectorAll("*")].find(x => x.children.length === 0 && x.textContent?.trim() === "Cut"); const out: string[] = []; let p: Element | null = e ?? null; for (let i = 0; i < 10 && p; i++) { out.push(p.tagName + "#" + p.id + "[" + (p.getAttribute("data-slot") ?? "") + "]"); p = p.parentElement; } return out; })));
  console.log("ALLACT", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll('[id*="Cut" i],[id*="openArtifact"],[id*="saveArtifact"]')].map(e => e.id))));
  console.log("SHELL", JSON.stringify(await matrix.readShell(s.page)).slice(0, 1500));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
