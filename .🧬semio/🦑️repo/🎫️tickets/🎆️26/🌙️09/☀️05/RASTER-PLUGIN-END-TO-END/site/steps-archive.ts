/** 📦️ Export Document and re-open it in a clean browser, by hand: pixels, a further stroke and its undo. */
import { fileURLToPath } from "node:url";
import type { Page } from "playwright";

const shot = `(async () => { window.__h.out.length = 0; const f = await window.__h.exportAs("PNG"); if (!f) return "no export"; const i = await window.__h.pixels(f[1]); let h = 0; for (let s = 0; s < i.d.length; s++) h = (Math.imul(h, 31) + i.d[s]) | 0; return i.w + "x" + i.h + " " + h; })()`;

export default async (page: Page, say: (...text: unknown[]) => void, state: () => Promise<string>) => {
  const covering = (target: Page) => target.evaluate(`(() => { const s = document.querySelector('[data-surface-id$=":raster-composite"] canvas').getBoundingClientRect(); const e = document.elementFromPoint(s.x + s.width * 0.48, s.y + s.height * 0.48); return e.tagName + " " + (e.closest("[id]")?.id ?? "") + " " + e.textContent.trim().slice(0, 80) + " inEditor=" + Boolean(e.closest('[data-surface-id$=":raster-composite"]')); })()`);
  const stroke = async (target: Page, at: number) => {
    await target.locator('[data-surface-id$=":raster-composite"]').getByRole("application").first().focus();
    await target.keyboard.press("b");
    await target.waitForTimeout(3000);
    const box = (await target.locator('[data-surface-id$=":raster-composite"] canvas').first().boundingBox())!, x = box.x + box.width * at, y = box.y + box.height * at;
    await target.mouse.move(x - 8, y - 8);
    await target.mouse.down();
    await target.mouse.move(x + 8, y + 8, { steps: 8 });
    await target.mouse.up();
    await target.waitForTimeout(6000);
  };
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  say("import", String(await page.evaluate('window.__h.importImage(128, 128, "image/png")')));
  await page.waitForTimeout(8000);
  say("under pointer", await covering(page));
  await stroke(page, 0.48);
  const saved = await page.evaluate(shot);
  say("saved", saved, await state());
  say("export-document", String(await page.evaluate('window.__h.exportAs("Document").then((f) => { window.__kept = f; return f ? f[0] + " " + f[1].size : "no file"; })')));
  const bytes = await page.evaluate("window.__kept[1].arrayBuffer().then((b) => Array.from(new Uint8Array(b)))") as number[];
  const name = String(await page.evaluate("window.__kept[0]"));
  const context = await page.context().browser()!.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 } });
  await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
  const again = await context.newPage();
  await again.goto(page.url(), { waitUntil: "commit" });
  await again.waitForFunction(() => document.querySelector("[data-semio-os-ready]"), undefined, { timeout: 90_000 });
  await again.waitForTimeout(4000);
  say("pick", await again.evaluate('window.__h.pick("Import Document")'));
  say("give", await again.evaluate(([list, file]) => (window as any).__h.give(new Blob([new Uint8Array(list as number[])]), file), [bytes, name] as const));
  await again.waitForTimeout(12000);
  const read = () => again.evaluate(`JSON.stringify({ layers: JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]').getAttribute("data-layers-json")).map(l => [l.name, String(l.imageKey ?? "").slice(-6)]), notices: [...document.querySelectorAll('[role=alert],[role=status],[data-notice-code]')].map(n => n.textContent.trim().slice(0, 160)).filter(Boolean) })`);
  say("reopened", await read());
  say("reopened pixels", await again.evaluate(shot), "saved was", saved);
  say("under pointer reopened", await covering(again));
  await stroke(again, 0.58);
  const painted = await again.evaluate(shot);
  say("after new stroke", painted);
  await again.evaluate('window.__h.menu("Edit", "Undo")');
  await again.waitForTimeout(8000);
  say("after undo", await again.evaluate(shot), "expect", saved);
  await again.evaluate('window.__h.menu("Edit", "Redo")');
  await again.waitForTimeout(8000);
  say("after redo", await again.evaluate(shot), "expect", painted);
};
