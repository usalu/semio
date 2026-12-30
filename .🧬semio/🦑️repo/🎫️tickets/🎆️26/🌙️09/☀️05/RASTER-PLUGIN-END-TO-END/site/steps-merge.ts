/** 🔽️ Merge Down over a large photo: keeps both exports and describes them. */
import { writeFileSync } from "node:fs";
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void) => {
  const layers = () => page.evaluate(`JSON.stringify(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]').getAttribute("data-layers-json")).map(l => [l.name, l.width, l.height, l.visible, l.blendMode]))`);
  const keep = async (name: string) => {
    const data = String(await page.evaluate(`(async () => { window.__h.out.length = 0; const f = await window.__h.exportAs("PNG"); return await new Promise((done) => { const r = new FileReader(); r.onload = () => done(r.result); r.readAsDataURL(f[1]); }); })()`));
    writeFileSync(`/private/tmp/claude-501/s/331591089624/scratchpad/${name}.png`, Buffer.from(data.split(",")[1]!, "base64"));
    say(name, await page.evaluate(`(async () => { const b = await (await fetch("${data.slice(0, 0)}" || "data:,")).blob(); return ""; })()`).catch(() => ""));
  };
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  await page.evaluate('window.__h.importImage(4000, 3000, "image/jpeg")');
  await page.waitForTimeout(45000);
  await page.evaluate('window.__h.importImage(700, 700, "image/png")');
  await page.waitForTimeout(20000);
  say("layers before", await layers());
  await keep("merge-before");
  await page.waitForTimeout(3000);
  say("menu", await page.evaluate('window.__h.menu("Actions", "Merge Down")'));
  await page.waitForTimeout(3000);
  const run = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  if (await run.count() && String(await run.getAttribute("id")).includes("merge")) await run.click();
  await page.waitForTimeout(20000);
  say("layers after", await layers());
  say("notices", await page.evaluate(`[...document.querySelectorAll('[role=alert],[role=status],[data-notice-code]')].map(n => n.textContent.trim().slice(0, 200)).filter(Boolean).join(" | ")`));
  await keep("merge-after");
};
