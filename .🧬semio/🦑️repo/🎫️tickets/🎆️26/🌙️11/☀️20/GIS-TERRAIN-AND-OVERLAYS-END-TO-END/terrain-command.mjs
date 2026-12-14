const categories = {
  importElevationGrid: "transfer", exportElevationGrid: "transfer", importGeoJson: "transfer", exportGeoJson: "transfer",
  exportArtifactDocument: "transfer", importArtifactDocument: "transfer",
  clearOverlays: "document", editElevation: "document", gradeTerrainRegion: "document", generateTerrainContours: "document",
};

export function terrainCommand(page, id) {
  const category = categories[id];
  if (!category) throw Error(`Unknown Terrain app command: ${id}`);
  const key = `app.gis.s.gis.gisterrain@1/*#editor.${id}`;
  const open = async () => {
    for (const id of ["framework.category.command", `command.category.${category}`]) {
      const tab = page.locator(`[data-tab-id="${id}"]:visible`).first();
      if (await tab.getAttribute("aria-pressed") !== "true" && await tab.getAttribute("aria-selected") !== "true") await tab.click();
    }
  };
  return {
    waitFor: async options => { await open(); await page.locator(`[id="command.${key}"]`).waitFor(options); },
    click: async () => { await open(); await page.locator(`[id="command.${key}"]`).click(); },
    execute: async () => page.locator(`[id="command-${key}-execute"]`).click(),
    form: () => page.locator(`[id="command.category.${category}.form"]`),
  };
}
