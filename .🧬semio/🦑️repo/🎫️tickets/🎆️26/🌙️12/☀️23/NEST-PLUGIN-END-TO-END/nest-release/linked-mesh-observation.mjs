import assert from "node:assert/strict";

/** 🕸️ Exercises the owned mesh target before and after restoring the document. */
export async function inspectLinkedMesh(page, { awaitReady, startNest, startupTimeout }) {
  const scale = page.locator('[data-ui-node-key="nest-nest3d-inspector.scaleX.control"]');
  const targetLabel = page.getByText("Linked tetrahedron", { exact: true });
  const canvas = page.locator("canvas:visible").first();
  const containers = page.locator('[data-slot="mode-dock-tab"][data-window-id="nest3d-containers"]').getByRole("tab");
  const layout = page.locator('[data-slot="mode-dock-tab"][data-window-id="nest3d-layout"]').getByRole("tab");
  const pickTarget = async () => {
    await containers.click();
    const row = page.getByRole("row").filter({ has: targetLabel });
    await row.getByText("Linked tetrahedron", { exact: true }).click();
    if (!await scale.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await scale.waitFor({ state: "visible", timeout: startupTimeout });
  };
  const waitScale = async value => {
    await page.waitForFunction(
      expected => Number(document.querySelector('[data-ui-node-key="nest-nest3d-inspector.scaleX.control"]')?.value) === expected,
      value, { timeout: startupTimeout },
    );
  };
  const checkGeometry = async () => {
    await layout.click();
    await canvas.waitFor({ state: "visible", timeout: startupTimeout });
    const warning = /Packing layout — linked geometry unavailable/;
    assert.equal(await page.getByLabel(warning).count(), 0, "The linked mesh must resolve into the packing scene");
  };

  await pickTarget();
  await waitScale(1);
  await scale.fill("1.25");
  await scale.press("Tab");
  await checkGeometry();
  await pickTarget();
  await waitScale(1.25);
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  await page.getByRole("menuitem", { name: "Save", exact: true }).click();
  await page.locator('[aria-label="Saved in this browser"], [title="Saved in this browser"]').first()
    .waitFor({ state: "visible", timeout: startupTimeout });
  const response = await page.reload({ waitUntil: "domcontentloaded" });
  assert.ok(response?.ok(), "The linked example failed to restore");
  await containers.waitFor({ state: "visible", timeout: startupTimeout });
  await awaitReady();
  await pickTarget();
  await waitScale(1.25);
  await checkGeometry();
  const run = await startNest(page);
  const report = page.locator('[data-slot="mode-dock-tab"][data-window-id="nest3d-report"]').getByRole("tab");
  await report.click();
  const placed = page.getByRole("row").filter({ has: page.getByRole("cell", { name: "Placed copies", exact: true }) });
  await placed.getByRole("cell", { name: "1", exact: true }).waitFor({ state: "visible", timeout: startupTimeout });
  return { target: "Linked tetrahedron", restoredScale: 1.25, placedCopies: 1, run };
}
