export function terrainSurface(page, role) {
  if (role !== "editor" && role !== "viewer") throw Error("Terrain editor or viewer role required");
  return page.locator(`[data-surface-app-id="s.gis.gisterrain@1/*#${role}"][data-surface-role="${role}"]`).filter({ has: page.locator(".semio-world-3d-host") });
}
