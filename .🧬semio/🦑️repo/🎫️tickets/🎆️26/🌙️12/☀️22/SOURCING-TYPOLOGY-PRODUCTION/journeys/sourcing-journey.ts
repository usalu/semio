import "./setup.ts";
import { readable } from "./report.ts";
import { existsSync } from "node:fs";
import { moduleLabel } from "./demo-stock.ts";
import { column, resetFilters, showModules } from "./table.ts";
import { BAD, assert, awaitBeacon, byId, dismissIntroduction, join, out, root, runJourneys, session, stock, url, writeFile, type Browser, type Locator } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";

/** 🪵️ Sourcing curation editor journey (6081): boot, windows, pool, curation add/count/remove, drag both ways, filters, sort, example switch, undo/redo, grid canvas, preview, reload; English and German.
 * Usage: `bun sourcing-journey.ts [en|de ...]` with the native sourcing host answering on 6081 (override with `SOURCING_URL`).
 * Writes screenshots and `journey.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, t, pool, curated, preview, rowIn, countIn, settle, eventually, kinds } = s;
  const names = (scope: Locator) => column(scope, t.name);
  await page.setViewportSize({ width: 1800, height: 3600 });
  const verdict = readable(s.step, language);
  const step = (name: string, run: () => Promise<Record<string, unknown>>) => verdict(name, async () => { await resetFilters(page, pool()); return run(); });
  const named = (id: string) => byId(id)[language];
  try {
    await page.goto(url, { waitUntil: "commit", timeout: 60_000 });
    const beacon = await awaitBeacon(page, Date.now() + 300_000);
    await dismissIntroduction(page);
    await settle(3000);
    await step("boot without program/descriptor faults or page errors", async () => {
      assert.match(beacon ?? "", /^ready/u, `beacon ${beacon}`);
      assert.equal(s.faults.filter(line => line.startsWith("pageerror") || BAD.test(line)).length, 0, s.faults.join("\n"));
      return { beacon };
    });
    await step("Pool, Curated, Preview, Details and Grid windows render", async () => {
      for (const label of [t.pool, t.curated, t.preview, t.details, t.grid]) assert.equal(await page.getByRole("tabpanel", { name: label, exact: true }).count(), 1, `window ${label} missing`);
      return { windows: await page.evaluate(() => [...document.querySelectorAll("[data-window-id]")].map(element => element.getAttribute("data-window-id"))) };
    });
    await step("Pool lists the thirty demo objects", async () => {
      await eventually(async () => assert.deepEqual((await names(pool())).filter(name => kinds.includes(name)).sort(), [...kinds].sort()), 30_000);
      return { rows: (await names(pool())).length };
    });
    await step("Grid renders a 3D canvas", async () => {
      const canvases = await page.evaluate(() => [...document.querySelectorAll("canvas")].map(canvas => `${canvas.width}x${canvas.height}`));
      assert.ok(canvases.some(size => !size.startsWith("0x") && !size.endsWith("x0")), `canvases ${canvases}`);
      const bytes = (await page.getByRole("tabpanel", { name: t.grid, exact: true }).locator("canvas").first().screenshot()).length;
      assert.ok(bytes > 20_000, `grid canvas looks blank: ${bytes} bytes`);
      return { canvases, bytes };
    });
    const total = (await names(pool())).length;
    const target = named("wood-beams-gl24h-100x400");
    const curatedNames = () => names(curated());
    const poolCount = () => countIn(pool(), target).inputValue();
    const curatedCount = () => countIn(curated(), target).inputValue().catch(() => "absent");
    await step("curation add: Curated gains the row", async () => {
      await rowIn(pool(), target).getByRole("button", { name: `${t.increase}, ${target}`, exact: true }).click();
      await eventually(async () => { assert.ok((await curatedNames()).includes(target), "row absent in Curated"); assert.equal(await poolCount(), "1"); });
      return {};
    });
    await step("curation set count", async () => {
      for (const expected of ["2", "3"]) {
        await rowIn(curated(), target).getByRole("button", { name: `${t.increaseCount}, ${target}`, exact: true }).click();
        await eventually(async () => assert.equal(await curatedCount(), expected));
      }
      await eventually(async () => assert.equal(await poolCount(), "3"));
      return {};
    });
    await step("undo and redo of the count edit", async () => {
      await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      await page.keyboard.press("ControlOrMeta+z");
      await eventually(async () => assert.equal(await curatedCount(), "2", "undo did not revert the last count step"));
      const undone = await curatedCount();
      await page.keyboard.press("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await curatedCount(), "3"));
      return { undone, redone: await curatedCount() };
    });
    await step("Preview renders the selected kind", async () => {
      await rowIn(curated(), target).locator("td").nth(1).click();
      await eventually(async () => {
        assert.ok(!(await preview().innerText()).includes(t.noSelection), "still no selection");
        assert.ok(await preview().locator("canvas").count() > 0, "no preview canvas");
      }, 8000);
      return { canvases: await preview().locator("canvas").count() };
    });
    await step("curation remove", async () => {
      await rowIn(curated(), target).getByRole("button", { name: language === "en" ? `Remove ${target}` : `${target} entfernen`, exact: true }).click();
      await eventually(async () => { assert.ok(!(await curatedNames()).includes(target), "row still in Curated"); assert.equal(await poolCount(), "0"); });
      return {};
    });
    await step("drag pool to curated and back", async () => {
      const handle = (scope: Locator, name: string) => rowIn(scope, name).locator('[data-drag-role="transfer"]').first();
      const hint = language === "en" ? "Drag to window" : "Verschieben";
      await handle(pool(), kinds[0]).hover();
      await eventually(async () => assert.deepEqual(await page.getByRole("tooltip").allInnerTexts(), [hint], "drag hint tooltip"));
      assert.equal(await handle(pool(), kinds[0]).getAttribute("aria-label"), hint, "drag handle accessible name");
      await page.mouse.move(5, 5);
      await eventually(async () => assert.equal(await page.getByRole("tooltip").count(), 0, "drag hint stayed after the pointer left"));
      await handle(pool(), kinds[0]).dragTo(curated());
      await eventually(async () => assert.ok((await curatedNames()).includes(kinds[0]), "not added by drag"));
      await handle(curated(), kinds[0]).dragTo(pool());
      await eventually(async () => assert.ok(!(await curatedNames()).includes(kinds[0]), "not removed by drag back"));
      return {};
    });
    await step("filter by query", async () => {
      const box = pool().getByRole("textbox", { name: t.search, exact: true });
      const expected = stock.filter(row => [row.en, row[language]].some(name => name.toLowerCase().includes("ipe"))).map(row => row[language]).sort();
      await box.fill("ipe");
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected));
      await box.fill("");
      await eventually(async () => assert.equal((await names(pool())).length, total, "query not cleared"));
      return { listed: expected };
    });
    await step("filter by module", async () => {
      const expected = stock.filter(row => row.module === "wood-slabs").map(row => row[language]).sort();
      await showModules(page);
      await pool().getByRole("button", { name: moduleLabel("wood-slabs", language), exact: true }).click();
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected));
      await pool().getByRole("button", { name: language === "en" ? "All modules" : "Alle Module", exact: true }).click();
      await eventually(async () => assert.equal((await names(pool())).length, total, "module not cleared"));
      return { listed: expected };
    });
    await step("filter by typology", async () => {
      const select = pool().getByRole("combobox", { name: t.typology, exact: true });
      await select.click();
      const labels = await page.getByRole("option").allInnerTexts();
      await page.getByRole("option").nth(1).click();
      await eventually(async () => { const filtered = await names(pool()); assert.ok(filtered.length > 0 && filtered.length < total, `typology filter ${filtered}`); });
      const filtered = await names(pool());
      await select.click(); await page.getByRole("option").first().click();
      await eventually(async () => assert.equal((await names(pool())).length, total, "typology not cleared"));
      return { labels, filtered };
    });
    const restart = async () => {
      await page.reload();
      assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
      await dismissIntroduction(page); await settle(3000);
    };
    await step("filter by minimum availability", async () => {
      const input = pool().getByRole("spinbutton", { name: t.minimum, exact: true });
      try {
        await showModules(page);
        await input.fill("25"); await input.press("Enter");
        await eventually(async () => { const listed = await names(pool()); assert.deepEqual(listed.sort(), stock.filter(row => row.availability >= 25).map(row => row[language]).sort(), "min availability"); });
        const listed = await names(pool());
        await input.fill("0"); await input.press("Enter");
        await eventually(async () => assert.equal((await names(pool())).length, total, "min availability not cleared"));
        return { listed };
      } catch (error) {
        await restart();
        throw new Error(`${error}; page reloaded to isolate later steps`, { cause: error });
      }
    });
    await step("sort by availability", async () => {
      const header = pool().getByRole("columnheader", { name: t.availability, exact: true });
      const availabilities = async () => (await column(pool(), t.availability)).map(Number);
      const monotone = (values: number[], sign: number) => values.length > 1 && values.every((value, index) => index === 0 || sign * (value - values[index - 1]) >= 0);
      await header.getByRole("button").click();
      await eventually(async () => { const values = await availabilities(); assert.ok(monotone(values, 1) || monotone(values, -1), `unsorted ${values}`); });
      const first = await availabilities();
      const ascending = monotone(first, 1);
      assert.equal(await header.getAttribute("aria-sort"), ascending ? "ascending" : "descending", "aria-sort after the first click");
      await header.getByRole("button").click();
      await eventually(async () => assert.ok(monotone(await availabilities(), ascending ? -1 : 1), "second click did not reverse"));
      assert.equal(await header.getAttribute("aria-sort"), ascending ? "descending" : "ascending", "aria-sort after the second click");
      return { first, second: await availabilities(), ariaSort: await header.getAttribute("aria-sort") };
    });
    await step("example selector Demo to Empty to Demo", async () => {
      const selector = page.locator('[id="playground.navbar.fixture"]');
      await selector.click();
      const offered = await page.getByRole("option").allInnerTexts();
      const empty = page.getByRole("option", { name: /^(no example|empty|kein|leer)/iu });
      let wasEmpty: boolean | "not offered" = "not offered";
      if (await empty.count() > 0) {
        await empty.first().click();
        await eventually(async () => assert.ok(!(await names(pool())).includes(kinds[0]), "empty example kept rows"), 15000);
        wasEmpty = true;
        await selector.click();
      }
      await page.getByRole("option", { name: /demo/iu }).first().click();
      await eventually(async () => assert.ok((await names(pool())).includes(kinds[0]), `demo not loaded; offered ${offered}`), 15000);
      assert.notEqual(wasEmpty, "not offered", `the example selector offers only ${offered}: no empty example to switch to`);
      return { offered, wasEmpty };
    });
    await step("folder save, reload and reconnect keep the curated state", async () => {
      const folder = join(root, ".cache/b/p/m/sourcing-data", `journey-${language}-${Date.now()}`);
      if ((await page.locator("#s-sync-status").count()) === 0) return { notOffered: "this host has no folder backend; the persistence journey proves what a reload keeps" };
      await page.locator("#s-sync-status").click();
      await page.locator("[id='ui.utilities.group.sync']").click();
      await page.locator("[id='framework.sync.folder']").click();
      await page.locator("[id='framework.sync.folder.path']").fill(folder);
      await page.getByRole("button", { name: language === "en" ? "Attach" : "Verbinden", exact: true }).click();
      await settle(2500);
      await rowIn(pool(), kinds[2]).getByRole("button", { name: `${t.increase}, ${kinds[2]}`, exact: true }).click();
      await eventually(async () => assert.ok((await curatedNames()).includes(kinds[2]), "not curated"));
      await eventually(async () => assert.ok(existsSync(join(folder, ".semio", "events.semio")), "folder holds no saved archive"), 20000);
      await settle(3000);
      await page.reload();
      assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
      await dismissIntroduction(page);
      await eventually(async () => assert.equal(await page.locator("#s-folder-reconnect").count(), 1, "reload offered no folder reconnect"), 30000);
      assert.ok(!(await curatedNames()).includes(kinds[2]), "curated state present before reconnect");
      await page.locator("#s-folder-reconnect").click();
      await eventually(async () => assert.ok((await curatedNames()).includes(kinds[2]), "curated row lost after reconnect"), 30000);
      await eventually(async () => assert.equal(await page.locator("[data-semio-folder-reconnect]").count(), 0, "reconnect offer stayed after reconnect"), 15000);
      return { folder, curated: await curatedNames() };
    });
  } finally {
    await s.shot("final").catch(() => undefined);
    await writeFile(join(out, `console-${language}.txt`), `${s.faults.join("\n")}\n`);
    await s.context.close();
  }
}

await runJourneys("journey", journey);
