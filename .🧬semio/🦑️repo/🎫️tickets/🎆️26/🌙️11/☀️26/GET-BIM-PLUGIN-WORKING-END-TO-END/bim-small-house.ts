/** 🏡️ Acceptance scenario `small-house`: a small house as an architect draws it, from an empty model to an IFC file and back, with the pointer on the plan and typed lengths, never a command call where a tool exists.
 * A step that fails keeps its evidence (`bim-evidence.ts`) and the next one goes on. The file is measured by `bim-small-house-ifc.py`.
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --out <directory> [--steps a,b]`, or as the runner's scenario `small-house`. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chooseBim, openFile, openWith } from "./bim-acceptance-gaps.ts";
import { createDriver, launchEditorPage, type Driver } from "./bim-editor-driver.ts";
import { keepEvidence } from "./bim-evidence.ts";
import { countDifferences, ledger, parseScenarioOptions, type Counts, type Options, type Point } from "./bim-model-from-scratch-plan.ts";
import { runSteps } from "./bim-steps.ts";
import { ROUND_TRIP, SMALL, SMALL_ADDS, smallHouseIfc } from "./bim-small-house-plan.ts";

export const SMALL_IFC = "Small-House.ifc";
/** 🔁️ The model read back from the first file, exported once more: its dimensions tell what the way there and back kept. */
export const SMALL_IFC_AGAIN = "Small-House-Again.ifc";
/** 📄️ The entry File > New in the shown menu; its accessible name may carry the row number before and the shortcut behind. */
export const NEW_ENTRY = /^(\d\s*)?(New|Neu)(?![\p{L}\p{N}])/u;

/** 📏️ About the pixels of one metre after `makeRoom`; only the direction from the last corner to the pointer depends on it, the lengths are typed. */
const METRE = 23.4;

/** 🧭️ The steps in the order an author takes them; each starts from what the one before left. */
export function smallHouseSteps(driver: Driver, options: Pick<Options, "out">, model: () => Counts): readonly (readonly [string, () => Promise<void>])[] {
  const { page, arm, at, click, counts, expect, hover, idle, note, press, properties, settle, show, surface, type, visible, inferred } = driver;
  const on = (point: Point): Point => at(point[0], point[1]);
  const pick = async (point: Point) => { await idle(); await press("v"); await click(on(point)); await settle(1000); };
  const measured = async (what: string, key: string, wanted: number, tolerance: number) => { const value = await inferred(key); expect(value !== null && Math.abs(value - wanted) <= tolerance, `${what} measures ${value}, drawn ${wanted}`); };
  const place = async (key: string, points: readonly Point[]) => { await arm(key); for (const point of points) { await hover(on(point)); await click(on(point)); await settle(1000); } await idle(); };
  return [
    ["new", async () => {
      await driver.boot();
      await click(page.locator('[id="ui.menuBar.file"]').first());
      await settle(400);
      const entry = page.getByRole("menuitem", { name: NEW_ENTRY }).first();
      if (await visible(entry)) await click(entry);
      else { note("the File menu has no New: an empty model can only be had by choosing No example"); await press("Escape"); }
      await settle(2000);
      const left = countDifferences({}, await counts(), ["building", "storey", "wall"]);
      expect(left.length === 0, `the new model is not empty, it opens with parts of an example: ${left.join(", ")}`);
    }],
    ["outline", async () => {
      await idle();
      await driver.makeRoom();
      const before = await surface("plan").screenshot();
      await arm("w");
      let from = await driver.within("plan", 0.3, 0.5);
      await click(from);
      await settle(600);
      for (const { towards, length } of SMALL.outline) {
        await hover([from[0] + towards[0] * 90, from[1] - towards[1] * 90]);
        await type(String(length));
        await press("Enter");
        await settle(900);
        from = [from[0] + towards[0] * length * METRE, from[1] - towards[1] * length * METRE];
      }
      await idle();
      await settle(1500);
      await driver.fitPlan(before, SMALL.width, SMALL.depth);
      await pick([SMALL.width / 4, 0]);
      await properties();
      await measured("the first wall", "length", SMALL.width, 0.05);
    }],
    ["partition", async () => {
      await arm("w");
      await click(on([SMALL.partition, 0]));
      await hover(on([SMALL.partition, SMALL.depth]));
      await click(on([SMALL.partition, SMALL.depth]));
      await idle();
      await pick([SMALL.partition, SMALL.depth / 3]);
      await properties();
      await measured("the partition", "length", SMALL.depth, 0.35);
    }],
    ["doors", () => place("d", SMALL.doors)],
    ["windows", () => place("n", SMALL.windows)],
    ["slab", async () => {
      await arm("Shift+S");
      await click(on([2, 2]));
      await settle(1500);
      await idle();
    }],
    ["rooms", async () => {
      await place("p", SMALL.rooms);
      await pick(SMALL.rooms[0]!);
      await properties();
      await measured("the first room", "area", SMALL.partition * SMALL.depth, 6);
    }],
    ["stair", () => place("t", SMALL.stair)],
    ["dimension", async () => {
      await arm("Shift+D");
      await click(on([0, 0]));
      await click(on([SMALL.width, 0]));
      await press("Enter");
      await click(on([SMALL.width / 2, -1]));
      await idle();
    }],
    ["upper-storey", async () => {
      await driver.addStorey();
      await driver.downFromEmpty(SMALL.width, SMALL.depth);
      await pick([SMALL.width / 4, 0]);
      await press("Shift+A");
      await driver.action("plan", "copyToStoreys", { range: "All storeys above" });
    }],
    ["roof", async () => {
      await idle();
      await click(await driver.within("plan", 0.05, 0.95));
      await press("PageUp");
      await settle(1500);
      await arm("r");
      await driver.drag(on([0, 0]), on([SMALL.width, SMALL.depth]));
      await idle();
      await press("PageDown");
      await settle(1000);
    }],
    ["section", async () => {
      await arm("Shift+E");
      await click(on([-1, 2.5]));
      await click(on([SMALL.width + 1, 2.5]));
      await settle(600);
      await click(on([SMALL.width / 2, 4]));
      await settle(2000);
      await idle();
    }],
    ["sheet", async () => {
      await driver.action("plan", "createEntity", { kind: "Sheet" });
      await arm("Shift+V", "sheet");
      await click(await driver.within("sheet", 0.5, 0.5));
      await settle(2000);
      await idle();
    }],
    ["schedule", async () => {
      await show("schedule");
      await click(surface("schedule").getByRole("button", { name: "New Door schedule" }).first());
      await settle(2000);
    }],
    ["undo-redo", async () => {
      await idle();
      await show("plan");
      await click(await driver.within("plan", 0.05, 0.95));
      const before = await counts();
      await driver.undo(5);
      expect(countDifferences(before, await counts()).length > 0, "five times undo changed nothing");
      for (let index = 0; index < 5; index += 1) await press("ControlOrMeta+Shift+z");
      await settle(2500);
      const wrong = countDifferences(before, await counts());
      expect(wrong.length === 0, `redo does not bring back what undo took: ${wrong.join(", ")}`);
    }],
    ["reload", async () => {
      const before = await counts();
      await driver.reload();
      const wrong = countDifferences(before, await counts());
      expect(wrong.length === 0, `the reloaded model differs: ${wrong.join(", ")}`);
    }],
    ["export", async () => {
      const now = await counts();
      const file = await driver.download(SMALL_IFC, () => driver.action("world", "exportModel", { format: "ifc4" }));
      expect(file.subarray(0, 12).equals(Buffer.from("ISO-10303-21")), "the export is no IFC file");
      await writeFile(join(options.out, "small-house.json"), `${JSON.stringify({ model: now, ifc: smallHouseIfc(now) }, null, 2)}\n`);
    }],
    ["import", async () => {
      const before = model();
      await openFile(driver, join(options.out, SMALL_IFC));
      const dialog = openWith(driver);
      await dialog.waitFor({ state: "visible", timeout: 60000 });
      await chooseBim(driver, dialog);
      await dialog.waitFor({ state: "hidden", timeout: 10000 });
      await settle(8000);
      await show("plan");
      const wrong = countDifferences(before, await counts(), ROUND_TRIP);
      expect(wrong.length === 0, `the file read back differs: ${wrong.join(", ")}`);
    }],
    ["export-again", async () => {
      const file = await driver.download(SMALL_IFC_AGAIN, () => driver.action("world", "exportModel", { format: "ifc4" }));
      expect(file.subarray(0, 12).equals(Buffer.from("ISO-10303-21")), "the second export is no IFC file");
    }],
  ];
}

/** 🏃️ The whole scenario on a page. */
export const runSmallHouse = (driver: Driver, options: Pick<Options, "out" | "steps">, pageErrors: string[] = [], evidence?: (step: string, findings: readonly string[]) => Promise<unknown>, log?: (line: string) => void) => runSteps(driver, (model) => smallHouseSteps(driver, options, model), SMALL_ADDS, options, pageErrors, evidence, log);

async function main(options: Options): Promise<number> {
  await mkdir(options.out, { recursive: true });
  const { browser, page, errors, heard } = await launchEditorPage();
  try {
    const { results, model } = await runSmallHouse(createDriver(page, options.url, options.out), options, errors, (step, findings) => keepEvidence(page, heard, options.out, step, findings));
    const summary = ledger(results);
    await writeFile(join(options.out, "small-house-report.json"), `${JSON.stringify({ url: options.url, when: new Date().toISOString(), model, ...summary, steps: results }, null, 2)}\n`);
    console.log(`failed: ${summary.failed.join(", ") || "none"}; clicks=${summary.total.clicks} keys=${summary.total.keys} ms=${summary.total.ms}; report: ${join(options.out, "small-house-report.json")}`);
    return summary.failed.length === 0 ? 0 : 1;
  } finally { await browser.close(); }
}

if (import.meta.main) process.exit(await main(parseScenarioOptions(process.argv.slice(2), process.env)));
