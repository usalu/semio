import assert from "node:assert/strict";
import type { Page } from "playwright";
import { verifyWorkpiece } from "./pages-editor-acceptance.ts";

const worldSelector = '[data-window-instance-id="process-workpiece"][data-meshes-json]';

/** 👆️ Moves a cut preview with a real touch gesture and commits only after lifting the finger. */
export async function verifySawTouchPlacement(page: Page): Promise<void> {
  const active = page.getByText("Generic Saw · Cut", { exact: false }).first();
  const arm = async () => {
    const panel = page.getByRole("button", { name: "Panel", exact: true });
    if (await panel.getAttribute("aria-pressed") !== "true") await panel.tap();
    const catalogue = page.getByRole("button", { name: "Catalogue", exact: true }).filter({ visible: true }).first();
    if (await catalogue.getAttribute("aria-pressed") !== "true") await catalogue.tap();
    const saw = page.getByRole("treeitem", { name: "Generic Saw — Cut", exact: true });
    await saw.getByRole("button", { name: "Place capability", exact: true }).tap();
    await active.waitFor();
    await panel.tap();
    await page.getByRole("button", { name: "Panel", exact: true, pressed: false }).waitFor();
    await active.waitFor();
  };
  await arm();

  const world = await verifyWorkpiece(page, "process-workpiece");
  const baseline = await world.getAttribute("data-meshes-json");
  assert.ok(baseline);
  await page.getByRole("button", { name: "Utilities", exact: true }).tap();
  await page.getByRole("button", { name: "Select", exact: true }).filter({ visible: true }).tap();
  await active.waitFor({ state: "hidden" });
  assert.ok(await world.getAttribute("data-meshes-json") === baseline, "Selecting the default utility changed the workpiece");
  await arm();

  const bounds = await world.locator("canvas").first().boundingBox();
  assert.ok(bounds && bounds.width >= 160 && bounds.height >= 160, "Workpiece has no touch surface");
  const start = { x: Math.round(bounds.x + bounds.width / 2), y: Math.round(bounds.y + bounds.height / 2), id: 1 };
  const client = await page.context().newCDPSession(page);
  const readPreview = async (previous: string | null) => {
    try {
      await page.waitForFunction(({ locator, baseline, previous }) => {
        const current = document.querySelector<HTMLElement>(locator);
        if (!current) return false;
        const preview = current.dataset.engagementPreviewJson;
        return current.dataset.meshesJson !== baseline || (preview && preview !== previous);
      }, { locator: worldSelector, baseline, previous }, { timeout: 15_000 });
    } catch (error) {
      throw new Error(previous ? "Touch did not update the held cut preview" : "Touch did not show a cut preview on contact", { cause: error });
    }
    assert.ok(await world.getAttribute("data-meshes-json") === baseline, "Touch mutated the workpiece before release");
    const preview = await world.getAttribute("data-engagement-preview-json");
    assert.ok(preview && preview !== previous, "Touch did not move the cut preview");
    const segments = JSON.parse(preview) as { kind?: string; role?: string; state?: string }[];
    assert.ok(segments.some(item => item.kind === "segment" && item.role === "cut" && item.state === "ok"),
      "Touch did not produce an accepted cut preview");
    await active.waitFor();
    return preview;
  };
  const startAndMove = async () => {
    await client.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [start] });
    const initial = await readPreview(null);
    await client.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ ...start, x: start.x + 35, y: start.y + 15 }] });
    await readPreview(initial);
  };
  try {
    await startAndMove();
    await client.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    await active.waitFor({ state: "hidden" });
    await page.locator(worldSelector + "[data-engagement-preview-json]").waitFor({ state: "detached" });
    assert.ok(await world.getAttribute("data-meshes-json") === baseline, "Cancelling touch changed the workpiece");

    await arm();
    await startAndMove();
    await client.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await page.waitForFunction(({ locator, baseline }) => {
      const current = document.querySelector<HTMLElement>(locator);
      return current && current.dataset.meshesJson !== baseline && !current.dataset.engagementPreviewJson;
    }, { locator: worldSelector, baseline }, { timeout: 20_000 });
    await active.waitFor({ state: "hidden" });
  } finally {
    await client.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] }).catch(() => undefined);
    await client.detach();
  }
}
