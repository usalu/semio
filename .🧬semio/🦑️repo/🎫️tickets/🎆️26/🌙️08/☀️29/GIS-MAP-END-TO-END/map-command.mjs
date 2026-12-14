const command = "app.gis.s.gis.gismap@1/*#editor.addFeature";

async function openTab(page, id) {
  const tab = page.locator('[data-tab-id="' + id + '"]:visible').first();
  if (await tab.getAttribute("aria-pressed") !== "true" && await tab.getAttribute("aria-selected") !== "true") await tab.click();
}

export async function stageMapFeatureCommand(page, label, position) {
  await openTab(page, "framework.category.command");
  await openTab(page, "command.category.document");
  await page.locator('[id="command.' + command + '"]').click();
  await page.locator('[id="command.' + command + '.arg.label"] input').fill(label);
  if (position) {
    await page.locator('[id="command.' + command + '.arg.lon"] input').fill(String(position.longitude));
    await page.locator('[id="command.' + command + '.arg.lat"] input').fill(String(position.latitude));
  }
}

export async function executeMapFeatureCommand(page) {
  await page.locator('[id="command-' + command + '-execute"]').click();
}

export async function invokeMapTransferCommand(page, action) {
  if (!["exportArtifactDocument", "importArtifactDocument"].includes(action)) throw new Error("Expected a Map document transfer command");
  await openTab(page, "framework.category.command");
  await openTab(page, "command.category.transfer");
  await page.locator('[id="command.app.gis.s.gis.gismap@1/*#editor.' + action + '"]').click();
}
