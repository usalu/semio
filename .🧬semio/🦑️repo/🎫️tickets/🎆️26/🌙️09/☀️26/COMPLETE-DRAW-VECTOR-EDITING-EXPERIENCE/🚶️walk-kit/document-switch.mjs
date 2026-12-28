/** 🔀️ Proves the document switch in a built browser-store page: the old drawing stays in the library, the chosen one is a
 * document of its own, input during the opening changes neither, and nothing spoken reads `[object …]`.
 * Run: TRIAL_LIB=<…/walk/lib.mjs> [TRIAL_URL=…] node document-switch.mjs */
import { pathToFileURL } from "node:url";
const L = await import(pathToFileURL(process.env.TRIAL_LIB).href);
const spoken = page => page.evaluate(() => [...document.querySelectorAll('[role="alert"],[role="status"]')].map(e => e.textContent).join("|"));
for (const locale of ["en", "de"]) {
  const context = await L.open(`switch-${locale}`, true, locale), page = await L.visit(context, locale);
  await L.draw(page, "r", [0.2, 0.2], [0.4, 0.4]); await L.saved(page); await page.waitForTimeout(1500);
  const before = await L.records(page), box = await L.surface(page).boundingBox(), at = (x, y) => [box.x + box.width * x, box.y + box.height * y];
  L.check(`${locale} banners are words`, !(await spoken(page)).includes("[object"), await spoken(page));
  await page.locator('[id="playground.navbar.fixture"]').first().click();
  await page.evaluate(() => {
    const seen = window.__switch = {}, watch = new MutationObserver(() => {
      const cover = document.querySelector("[data-semio-document-switch]");
      if (cover) seen.covered ??= performance.now();
      else if (seen.covered) { watch.disconnect(); seen.uncovered = performance.now(); requestAnimationFrame(() => requestAnimationFrame(() => { seen.painted = performance.now(); })); }
    });
    watch.observe(document.body, { subtree: true, childList: true });
    addEventListener("pointerdown", () => { seen.chosen = performance.now(); }, { capture: true, once: true });
  });
  await page.getByRole("option").last().click();
  const cover = page.locator("[data-semio-document-switch]");
  await cover.waitFor({ timeout: 3000 });
  L.check(`${locale} old surface takes no input`, await L.surface(page).evaluate(e => !!e.closest("[inert]")));
  await page.keyboard.press("r"); await page.mouse.move(...at(0.6, 0.6)); await page.mouse.down(); await page.mouse.move(...at(0.8, 0.8), { steps: 4 }); await page.mouse.up();
  await cover.waitFor({ state: "detached", timeout: 15000 });
  await page.waitForFunction(() => window.__switch.painted !== undefined, undefined, { timeout: 5000 });
  const at1 = await page.evaluate(() => window.__switch), took = Math.round(at1.painted - at1.chosen);
  L.check(`${locale} opened within 1000 ms of the choice`, took <= 1000, `${took} ms: covered after ${Math.round(at1.covered - at1.chosen)}, shown after ${Math.round(at1.uncovered - at1.covered)} more, painted after ${Math.round(at1.painted - at1.uncovered)} more`);
  await page.waitForTimeout(1500);
  const after = await L.records(page), old = after.heads.find(h => h.id === before.heads[0].id);
  L.check(`${locale} old drawing is kept unchanged`, after.entries.length === 2 && old?.revision === before.heads[0].revision, JSON.stringify(after.heads));
  L.check(`${locale} new drawing is empty`, (await L.layers(page)) === 0, String(await L.layers(page)));
  await L.draw(page, "r", [0.3, 0.3], [0.5, 0.5]); await L.saved(page); await page.waitForTimeout(1500);
  const drawn = await L.records(page);
  L.check(`${locale} later edits go to the new drawing only`, drawn.heads.find(h => h.id === old.id).revision === old.revision && drawn.heads.some(h => h.id !== old.id && h.revision > 1), JSON.stringify(drawn.heads));
  await page.reload(); await L.ready(page); await page.waitForTimeout(3000);
  L.check(`${locale} reload opens the new drawing`, (await L.layers(page)) === 1, String(await L.layers(page)));
  await context.close();
}
L.finish();
