import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import { offerPictureFixtureV1, patternImage, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";
import fixture from "./raster-reorder-keyboard.fixture.json" with { type: "json" };

type Layer = { id: string; name: string; imageKey?: string; children?: Layer[] };
type Gate = { emptyExample(page: Page): Promise<void> };
const composite = "[data-surface-id$=\":raster-composite\"]";
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const layers = async (page: Page): Promise<Layer[]> => JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]");

/** ⏱️ Waits for the renderer to publish the requested exact ordered identities. */
async function waitForOrder(page: Page, expected: readonly string[]): Promise<void> {
  const deadline = Date.now() + limit;
  for (;;) {
    const actual = (await layers(page)).map(layer => layer.id);
    if (JSON.stringify(actual) === JSON.stringify(expected)) return;
    if (Date.now() >= deadline) {
      const state = await page.evaluate(() => ({
        active: document.activeElement?.outerHTML.slice(0, 600),
        selected: [...document.querySelectorAll("[role=treeitem][aria-selected=true]")].map(row => ({ key: row.getAttribute("data-ui-node-key"), label: row.getAttribute("aria-label"), text: row.textContent?.trim().slice(0, 100) })),
        notices: [...document.querySelectorAll("[data-notice-code],[role=alert]")].map(node => node.textContent?.trim()).filter(Boolean),
      }));
      assert.deepEqual(actual, expected, `Layer order did not settle: ${JSON.stringify(state)}`);
    }
    await page.waitForTimeout(250);
  }
}

/** ⌨️ Exercises each advertised modifier from the focused selected layer and restores the original order. */
export async function verifyRasterKeyboardReorder(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const first = await layers(page);
  assert.equal(first.length, 1, "The empty example starts with one pixel layer");
  const image = await patternImage(fixture.image.width, fixture.image.height, "png");
  assert.match(await offerPictureFixtureV1(page, fixture.image.name, "image/png", image), /^fed /u);
  const deadline = Date.now() + limit;
  while (true) {
    const current = await layers(page);
    if (current.length === 2 && current.at(-1)?.imageKey) break;
    assert.ok(Date.now() < deadline, "The second layer must arrive");
    await page.waitForTimeout(250);
  }
  await releasePictureFixturesV1(page);
  const stack = await layers(page), ids = stack.map(layer => layer.id), top = stack.at(-1)!;
  assert.equal(new Set(ids).size, 2, "The layers have distinct identities");
  assert.ok(top.imageKey, "The imported image is the top layer");
  assert.notEqual(stack[0]!.name, top.name, "The selected tree row has an unambiguous accessible label");
  const { row } = await artifactLayer(page, top.name);
  assert.equal(await page.getByRole("treeitem").filter({ has: page.getByText(top.name, { exact: true }), visible: true }).count(), 1);
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: limit });
  const tree = row.locator("xpath=ancestor::*[@role=tree and @aria-multiselectable=true][1]");
  assert.equal(await tree.count(), 1, "The selected layer belongs to the accessible layer tree");
  const reversed = [ids[1]!, ids[0]!];
  const trace = await page.evaluateHandle(() => {
    const rows: object[] = [];
    const record = (phase: string) => (event: KeyboardEvent) => {
      if (!event.shiftKey || !["ArrowUp", "ArrowDown"].includes(event.key) || rows.length >= 16) return;
      const target = event.target instanceof Element ? event.target.closest("[role=treeitem]") : null;
      rows.push({ phase, key: event.key, code: event.code, ctrl: event.ctrlKey, meta: event.metaKey, shift: event.shiftKey, prevented: event.defaultPrevented, target: target?.getAttribute("data-ui-node-key"), selected: target?.getAttribute("aria-selected"), active: target === document.activeElement });
    };
    const capture = record("capture"), bubble = record("bubble");
    document.addEventListener("keydown", capture, true);document.addEventListener("keydown", bubble);
    return { rows, stop: () => { document.removeEventListener("keydown", capture, true);document.removeEventListener("keydown", bubble); } };
  });
  try {
    for (const step of fixture.cases) {
      for (const [chord, expected] of [[step.down, reversed], [step.up, ids]] as const) {
        assert.equal(await row.getAttribute("aria-selected"), "true", `${step.modifier}: the same layer remains selected`);
        assert.equal(await row.evaluate(node => document.activeElement === node), true, `${step.modifier}: the selected tree item owns focus`);
        await page.keyboard.press(chord);
        await waitForOrder(page, expected);
      }
    }
    assert.equal(await row.getAttribute("aria-selected"), "true", "The selected layer survives the round trips");
    assert.equal(await row.evaluate(node => document.activeElement === node), true, "The selected tree item retains keyboard focus");
  } catch (error) {
    console.log("Keyboard reorder events", await trace.evaluate(value => value.rows));
    throw error;
  } finally {
    await trace.evaluate(value => value.stop());
    await trace.dispose();
  }
}
