/** 🏗️ Acceptance scenario `model-from-scratch`: a house from an empty model with real pointer and key input on visible controls only, never a command call. After every step the shown
 * result and the model (counts from the properties summary, sizes from the inferred rows) are checked, a screenshot is kept and clicks, keys and time are recorded; a step that cannot
 * be done is a finding and the run goes on. The exported IFC is read by the installed reader (`bim-model-from-scratch-ifc.py`).
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --out <directory> [--steps a,b]`, or as the runner's scenario `model-from-scratch`. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { keepEvidence } from "./bim-evidence.ts";
import { ADDS, HOUSE, countDifferences, expectedCounts, ifcExpectations, ledger, parseScenarioOptions, type Counts, type Options, type StepResult } from "./bim-model-from-scratch-plan.ts";

export const IFC_FILE = "Model-From-Scratch.ifc";

async function main(options: Options): Promise<number> {
  await mkdir(options.out, { recursive: true });
  const { browser, page, errors, heard } = await launchEditorPage();
  const driver = createDriver(page, options.url, options.out);
  const { note, settle, click, press, type, visible, surface, node, show, idle, properties, counts, inferred, action, arm, enter, at, download } = driver;
  const results: StepResult[] = [];
  let model: Counts = {};

  const step = async (name: string, run: () => Promise<void>) => {
    if (options.steps && !options.steps.includes(name) && name !== "empty") return;
    driver.begin();
    const started = Date.now();
    let passed = true;
    try {
      await run();
      const added = ADDS[name];
      if (added) {
        const found = await counts();
        const wrong = countDifferences(expectedCounts(model, added), found, Object.keys(added));
        if (wrong.length) { passed = false; driver.notes.push(...wrong); }
        model = found;
      }
      if (errors.length) driver.notes.push(...errors.splice(0).map((message) => `page error: ${message}`));
    } catch (error) {
      passed = false;
      note(error instanceof Error ? error.message.split("\n")[0]! : String(error));
      await idle().catch(() => undefined);
    }
    const screenshot = `${String(results.length + 1).padStart(2, "0")}-${name}.png`;
    const saved = await page.screenshot({ path: join(options.out, screenshot) }).then(() => screenshot, () => null);
    const { effort, notes } = driver;
    if (!passed) await keepEvidence(page, heard, options.out, screenshot.replace(/\.png$/u, ""), notes);
    results.push({ step: name, ...effort, ms: Date.now() - started, passed, screenshot: saved, findings: notes });
    console.log(`${passed ? "ok    " : "FAILED"} ${name.padEnd(18)} clicks=${effort.clicks} keys=${effort.keys} ms=${Date.now() - started}${notes.length ? ` | ${notes.join(" | ")}` : ""}`);
  };

  const run = async () => {
    await step("empty", async () => {
      await driver.boot();
      model = await counts();
      const elements = countDifferences({}, model, ["building", "storey", "wall", "slab", "roof"]);
      if (elements.length) note(`the empty model is not empty: ${elements.join(", ")}`);
    });
    await step("first-tool", async () => {
      await arm("w");
      await enter("0, 0");
      await enter("5<0");
      await idle();
      await settle(1500);
    });
    await step("first-tool-undo", async () => {
      await idle();
      await driver.undo();
      const undone = await counts();
      const left = countDifferences({}, undone, Object.keys(ADDS["first-tool"]!));
      if (left.length) throw new Error(`one undo does not remove the first wall with all it brought: ${left.join(", ")}`);
      model = undone;
    });
    await step("storeys", driver.drawStoreys);
    await step("grid", async () => {
      await arm("g");
      for (const line of HOUSE.grid) { await enter(line[0]); await enter(line[1]); }
    });
    await step("outer-walls", async () => {
      await driver.drawOuterWalls();
      await driver.pickWith("length", at(HOUSE.width / 2, 0));
      const length = await inferred("length");
      if (length === null || Math.abs(length - HOUSE.width) > 0.05) note(`the first outer wall is ${length} m long, typed ${HOUSE.width}`);
    });
    await step("inner-walls", driver.drawInnerWalls);
    await step("openings", driver.placeOpenings);
    await step("slab", async () => {
      await arm("Shift+S");
      const offer = page.getByText("Create Slab type", { exact: true }).first();
      if (await visible(offer)) await click(offer);
      await settle(1500);
      await click(at(2, 2));
      await settle(1500);
      const picked = await driver.pickWith("area", at(7, 1.5)).then(() => true, () => false);
      if (!picked) { note("no press on the area of the slab picks it in the plan"); return; }
      const area = await inferred("area");
      if (area === null || Math.abs(area - HOUSE.width * HOUSE.depth) > 8) note(`the slab area is ${area} m2, the walls enclose about ${HOUSE.width * HOUSE.depth} m2`);
    });
    await step("stair", async () => {
      await arm("t");
      await enter("5, 1");
      await enter("9, 1");
    });
    await step("roof", async () => {
      await arm("r");
      const offer = page.getByText("Create Roof type", { exact: true }).first();
      if (await visible(offer)) await click(offer);
      await settle(1500);
      for (const corner of ["0, 0", "10, 0", "10, 6", "0, 6", "0, 0"]) await enter(corner);
    });
    await step("copy-storey", async () => {
      await driver.pickWith("length", at(HOUSE.width / 2, 0));
      await press("Shift+A");
      await action("plan", "copyToStoreys", { range: "All storeys above" });
    });
    await step("second-wall-type", async () => {
      await driver.panel("Library", "Catalogue");
      await click(page.getByText("Add Wall type", { exact: true }).first());
      await settle(1500);
      await click(driver.byId("framework.panel.catalogue"));
      await settle(800);
      await driver.pickWith("length", at(4, 4.5));
      const field = node("bim-properties.wall_type.input");
      await click(field);
      await click(page.getByRole("option", { name: /^Wall type 2/u }).first());
      await settle(1500);
      if (!(await field.innerText().catch(() => field.inputValue())).includes("Wall type 2")) note("the wall type field does not show the new type");
    });
    await step("schedule", async () => {
      await show("schedule");
      await click(page.getByRole("button", { name: "New Door schedule", exact: true }).first());
      await settle(2000);
      const open = page.locator('[id*="bim-edit-schedule"]').getByRole("button", { name: "Show", exact: true }).first();
      if (await visible(open)) await click(open);
      const cell = page.locator('[id*="bim-edit-schedule"] textarea:visible, [id*="bim-edit-schedule"] [role="gridcell"] input:visible').first();
      await cell.waitFor({ timeout: 30000 });
      await click(cell);
      await press("ControlOrMeta+a");
      await type("Scratch cell");
      await press("Tab");
      await settle(2000);
      if ((await cell.inputValue()) !== "Scratch cell") note("the edited cell does not keep its value");
    });
    await step("dimension", async () => {
      await arm("Shift+D");
      await click(at(0, 0));
      await click(at(HOUSE.width, 0));
      await press("Enter");
      await click(at(HOUSE.width / 2, -1));
    });
    await step("section", async () => {
      await arm("Shift+E");
      await click(at(-1, 3.5));
      await click(at(HOUSE.width + 1, 3.5));
      await settle(600);
      await click(at(HOUSE.width / 2, 5));
      await settle(2000);
      await show("section");
      if ((await surface("section").locator("canvas").count()) === 0) note("the section window draws nothing");
    });
    await step("sheet", async () => {
      await action("plan", "createEntity", { kind: "Sheet" });
      await arm("Shift+V", "sheet");
      const area = await surface("sheet").boundingBox();
      if (!area) throw new Error("the sheet window has no visible surface");
      await click([area.x + area.width / 2, area.y + area.height / 2]);
      await settle(2000);
    });
    await step("pdf", async () => {
      const file = await download("Model-From-Scratch.pdf", () => action("sheet", "exportSheets", { format: "pdf" }));
      if (!file.subarray(0, 5).equals(Buffer.from("%PDF-"))) note("the sheet export is no PDF");
    });
    await step("ifc", async () => {
      const file = await download(IFC_FILE, () => action("plan", "exportModel", { format: "ifc4" }));
      if (!file.subarray(0, 12).equals(Buffer.from("ISO-10303-21"))) note("the model export is no STEP file");
      await writeFile(join(options.out, "model.json"), `${JSON.stringify({ model, ifc: ifcExpectations(model) }, null, 2)}\n`);
    });
    await step("undo-redo", async () => {
      await idle();
      const before = await counts();
      let presses = 0;
      while (presses < 120 && ((await counts()).wall ?? 0) + ((await counts()).storey ?? 0) > 0) { for (let index = 0; index < 5; index += 1) await press("ControlOrMeta+z"); presses += 5; await settle(1500); }
      if ((await counts()).wall) throw new Error(`walls remain after ${presses} undo presses`);
      for (let index = 0; index < presses; index += 1) await press("ControlOrMeta+Shift+z");
      await settle(5000);
      const wrong = countDifferences(before, await counts());
      if (wrong.length) throw new Error(`redo does not restore the model: ${wrong.join(", ")}`);
    });
    await step("reload", async () => {
      const before = await counts();
      await driver.reload();
      const wrong = countDifferences(before, await counts());
      if (wrong.length) throw new Error(`the reloaded model differs: ${wrong.join(", ")}`);
    });
  };

  try {
    await run();
  } finally {
    await browser.close();
  }
  const summary = ledger(results);
  await writeFile(join(options.out, "model-from-scratch.json"), `${JSON.stringify({ url: options.url, when: new Date().toISOString(), model, ...summary, steps: results }, null, 2)}\n`);
  console.log(`total clicks=${summary.total.clicks} keys=${summary.total.keys} ms=${summary.total.ms}; report: ${join(options.out, "model-from-scratch.json")}`);
  return summary.failed.length === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main(parseScenarioOptions(process.argv.slice(2), process.env)));
