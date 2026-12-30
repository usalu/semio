import "./setup.ts";
import { assert, join, out, runJourneys, writeFile, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { catalogueSize, stock, type Language } from "./demo-stock.ts";
import { close, open, tableRows } from "./ui.ts";

/** 🔀️ (h) Quick example switching: picks that supersede a load that is still running (which used to hang) end on the last pick, a restock can be left the same way, and the editor still answers; load times in milliseconds. English and German.
 * Usage (from the repository root, editor served on 6081): `bun <this file> [en|de ...]`. */

const BEAM = "wood-beams-gl24h-100x400";

async function journey(browser: Browser, language: Language) {
  const editor = await open(browser, language);
  const { page, eventually, step, settle } = editor;
  const l = { en: { none: "No example" }, de: { none: "Kein Beispiel" } }[language];
  const timingsMs: Record<string, number> = { firstContent: editor.firstContentMs, ready: editor.readyMs };
  const selector = page.locator('[id="playground.navbar.fixture"]');
  const listed = () => tableRows(editor.pool());
  const choose = async (name: string) => {
    await selector.click({ timeout: 30_000 });
    await page.getByRole("option", { name, exact: true }).click({ timeout: 30_000 });
  };
  const settled = async (rows: number, picked: string, timing?: string) => {
    const started = Date.now();
    while ((await listed()) !== rows && Date.now() - started < 150_000) await page.waitForTimeout(20);
    if (timing) timingsMs[timing] = Date.now() - started;
    assert.equal(await listed(), rows, `pool rows after picking ${picked}`);
    await settle(5000);
    assert.equal(await listed(), rows, `pool rows 5 s after picking ${picked}: a superseded load arrived late`);
    assert.equal((await selector.innerText()).trim(), picked, "the picker does not show the last pick");
  };
  try {
    await step("No example and Demo load, and their load times are measured", async () => {
      await choose(l.none);
      await settled(0, l.none, "loadNoExample");
      await choose("Demo");
      await settled(stock.length, "Demo", "loadDemo");
      return { timingsMs };
    });
    await step("six picks in quick succession end on the last one, Demo", async () => {
      for (const name of [l.none, "Demo", l.none, "Demo", l.none, "Demo"]) await choose(name);
      await settled(stock.length, "Demo", "quickToDemo");
      return { rows: await listed() };
    });
    await step("five picks in quick succession end on the last one, No example", async () => {
      for (const name of [l.none, "Demo", l.none, "Demo", l.none]) await choose(name);
      await settled(0, l.none, "quickToNoExample");
      return { rows: await listed() };
    });
    await step("leaving a running restock through the picker does not hang and ends on the last pick", async () => {
      await choose("Demo");
      await settled(stock.length, "Demo");
      await page.locator('[id$="/sourcing-pool-restock"]').click();
      await choose(l.none);
      await choose("Demo");
      const started = Date.now(), replaying = page.locator('[data-semio-time-travel-control="cancelReplay"]');
      let rows = -1;
      for (let same = 0; same < 10 && Date.now() - started < 180_000; await page.waitForTimeout(1000)) {
        const now = await listed();
        same = now === rows && await replaying.count() === 0 ? same + 1 : 0;
        rows = now;
      }
      timingsMs.demoAfterCancelledRestock = Date.now() - started;
      assert.equal(await replaying.count(), 0, "the document load never finished");
      assert.ok(rows === stock.length || rows === catalogueSize, `pool rows ${rows}: neither the example nor the example with the restock kept on it`);
      assert.equal((await selector.innerText()).trim(), "Demo", "the picker does not show the last pick");
      return { rows, catalogueSize };
    });
    await step("after all switching a row opens, a curates it and undo takes it back", async () => {
      await editor.select(BEAM);
      const count = async () => Number(await editor.row(BEAM).getByRole("spinbutton").first().inputValue());
      await page.keyboard.press("a");
      await eventually(async () => assert.equal(await count(), 1, "a did not curate"), 30_000);
      await editor.history("ControlOrMeta+z");
      await eventually(async () => assert.equal(await count(), 0, "undo did not take it back"), 30_000);
      return {};
    });
    await step("load times in milliseconds", async () => {
      for (const name of ["loadNoExample", "loadDemo", "quickToDemo", "quickToNoExample", "demoAfterCancelledRestock"]) assert.ok(Number.isFinite(timingsMs[name]), `${name} was not measured`);
      await writeFile(join(out, `timings-${language}.json`), `${JSON.stringify(timingsMs, null, 2)}\n`);
      return { timingsMs };
    });
  } finally {
    await close(editor);
  }
}

await runJourneys("switching", journey);
