import { writeFile } from "node:fs/promises";
import { runCadContext } from "./cad-journey-context.ts";
import { runCadEditing } from "./cad-journey-editing.ts";
import { runCadIo } from "./cad-journey-io.ts";
import { runCadViewer } from "./cad-journey-viewer.ts";
import { runChildHistory } from "./cad-child-history-probe.ts";
import { runObjRoundTrip } from "./cad-obj-roundtrip-journey.ts";
import { BAD, assert, boot, cad, names, timings, panelNames, runJourneys, session, observeArchiveLoads, readArchiveLoads, type Browser } from "./journey-kit.ts";

/** 📐️ Cad surfaces journey (6020): boot without faults, the four windows render non-blank, the artifact tree lists objects, select and hover, language applied; English and German.
 * Usage: `bun cad-journey.ts [en|de ...]` with the native cad host answering on 6020 (override with `CAD_URL`). Writes screenshots and `cad-journey.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, body, eventually } = s;
  const n = names[language], c = cad(page);
  const measureArchive = process.env.CAD_ARCHIVE_PROBE === "1";
  try {
    if (measureArchive) await observeArchiveLoads(page);
    const beacon = await boot(s);
    await step("boot without program/descriptor faults or page errors", async () => {
      assert.match(beacon ?? "", /^ready/u, `beacon ${beacon}`);
      assert.equal(s.faults.filter(line => line.startsWith("pageerror") || BAD.test(line)).length, 0, s.faults.join("\n"));
      return { beacon, readyMs: timings.readyMs, lang: await page.evaluate(() => document.documentElement.lang) };
    });
    await step("the four windows render and each is non-blank", async () => {
      const sizes: Record<string, number[]> = {};
      for (const name of n.windows) {
        await eventually(async () => assert.equal(await c.window(name).count(), 1, `window ${name} missing`));
        const canvases = c.window(name).locator("canvas"), count = await canvases.count();
        sizes[name] = [];
        for (let index = 0; index < count; index++) sizes[name]!.push((await canvases.nth(index).screenshot()).length);
        const text = (await c.window(name).innerText()).trim();
        assert.ok(sizes[name]!.some(size => size > 5_000) || text.length > 0, `window ${name} is blank`);
      }
      return { sizes };
    });
    await step("artifact tree lists objects", async () => {
      await c.awaitDocumentLoaded();
      await c.openPanel(panelNames[language].artifact);
      await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"));
      return { items: (await c.treeItems().allInnerTexts()).slice(0, 20), total: await c.treeCount() };
    });
    if (measureArchive) await step("the startup archive sends its terminal work count", async () => {
      const readLoads = () => readArchiveLoads(page);
      await eventually(async () => {
        const loads = await readLoads();
        assert.ok(loads.some(load => load.terminal?.state === "ready"), JSON.stringify(loads));
      }, 120_000);
      return { loads: await readLoads() };
    });
    await step("selecting a tree item marks it selected and the status counts it", async () => {
      const first = c.treeItems().first();
      await first.click();
      await eventually(async () => assert.equal(await first.getAttribute("aria-selected"), "true"));
      return { status: await c.statusText() };
    });
    await step("hover over a canvas does not fault", async () => {
      const box = await page.locator("canvas").first().boundingBox();
      assert.ok(box, "no canvas box");
      const before = s.faults.length;
      for (const f of [0.3, 0.5, 0.7]) await page.mouse.move(box.x + box.width * f, box.y + box.height * f, { steps: 4 });
      assert.equal(s.faults.length, before, s.faults.slice(before).join("\n"));
      return {};
    });
    await step("the interface speaks the selected language", async () => {
      const text = await body();
      for (const name of n.windows) assert.ok(text.includes(name), `${name} not visible`);
      assert.equal(await page.evaluate(() => document.documentElement.lang.slice(0, 2)), language);
      return {};
    });
  } finally { await s.context.close(); }
}
const started = process.env.SEMIO_CAD_JOURNEY_STARTED;
if (started) await writeFile(started, String(process.pid), { flag: "wx" });

await runJourneys("cad-journey", async (browser, language) => {
  await journey(browser, language);
  await runObjRoundTrip(browser, language);
  await runChildHistory(browser, language);
  await runCadIo(browser, language, "managed");
  await runCadEditing(browser, language);
  await runCadContext(browser, language, false);
  await runCadViewer(browser, language);
});
