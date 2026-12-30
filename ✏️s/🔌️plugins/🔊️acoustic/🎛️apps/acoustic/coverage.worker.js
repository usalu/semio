import { coverageRow } from "./engine.mjs";
let cancelled = false;
self.onmessage = async ({ data }) => {
  if (data.type === "cancel") {
    cancelled = true;
    return;
  }
  if (data.type !== "start") return;
  cancelled = false;
  try {
    for (let row = 0; row < data.grid.rows; row++) {
      if (cancelled) return;
      const cells = coverageRow(data.scene, data.sourceId, data.grid, row);
      self.postMessage({ type: "row", id: data.id, row, cells });
      await new Promise((resolve) => setTimeout(resolve, 0));
    }
    if (!cancelled) self.postMessage({ type: "done", id: data.id });
  } catch (error) {
    self.postMessage({ type: "error", id: data.id, message: String(error?.message || error) });
  }
};
