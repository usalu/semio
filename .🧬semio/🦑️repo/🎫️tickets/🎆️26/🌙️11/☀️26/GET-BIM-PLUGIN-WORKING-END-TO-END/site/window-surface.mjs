/** 🪟️ Matches the exact window slot in either the direct or instance-addressed surface form. */
export function pagesWindowSurface(id) {
  const direct = JSON.stringify("window:" + id);
  const suffix = JSON.stringify(JSON.stringify(id) + "]");
  return `:is([data-surface-id=${direct}], [data-surface-id^="window:"][data-surface-id$=${suffix}])`;
}

/** 🖼️ Reads a draw receipt for the settled world while requiring the authored mesh resource. */
export function pagesWorldDrawReceipt(selector, expectedMesh, root = document, matchInstance = false) {
  for (const surface of root.querySelectorAll(selector)) {
    const scene = surface.matches("[data-meshes-json]") ? surface : surface.querySelector("[data-meshes-json]");
    if (!scene) continue;
    const revision = scene.getAttribute("data-world-geometry-revision");
    const meshes = scene.getAttribute("data-meshes-json") ?? "";
    if (!revision || !meshes) continue;
    const canvas = scene.querySelector("canvas[data-world-geometry-drawn]");
    const vertices = Number(canvas?.dataset.worldGeometryVertices);
    if (!canvas || canvas.dataset.worldGeometryRevision !== revision || !Number.isSafeInteger(vertices) || vertices <= 0 ||
        canvas.width <= 0 || canvas.height <= 0) continue;
    const drawn = canvas.dataset.worldGeometryDrawn;
    try {
      const instances = JSON.parse(scene.getAttribute("data-instances-json") ?? "[]");
      const records = JSON.parse(meshes);
      if (!Array.isArray(records) || !records.some(row => row?.id === expectedMesh &&
          ((typeof row.content === "string" && row.content.length > 0) ||
            (Array.isArray(row.data?.indices) && row.data.indices.length > 0) ||
            (typeof row.data?.indices?.u32 === "string" && row.data.indices.u32.length > 0)))) continue;
      if (!Array.isArray(instances) || instances.some(row => !row || typeof row.id !== "string" || !row.id ||
          (row.meshId !== undefined && typeof row.meshId !== "string") ||
          (row.interactionId !== undefined && typeof row.interactionId !== "string"))) continue;
      const meshOf = row => row.meshId ?? row.id;
      const targetOf = row => row.interactionId ?? row.id;
      const matches = row => meshOf(row) === expectedMesh && (!matchInstance || row.id === expectedMesh);
      const direct = canvas.dataset.worldGeometryMesh === expectedMesh && instances.some(row => row.id === drawn && matches(row));
      let drawnIds = [];
      try { drawnIds = JSON.parse(canvas.dataset.worldGeometryDrawnIds ?? "[]"); } catch { }
      const groups = new Map();
      for (const row of instances) {
        const id = targetOf(row);
        groups.set(id, (groups.get(id) ?? true) && matches(row));
      }
      const grouped = Array.isArray(drawnIds) && drawnIds.every(id => typeof id === "string") && drawnIds.some(id => groups.get(id) === true);
      if (direct || grouped) return meshes.length;
    } catch { continue; }
  }
  return false;
}
