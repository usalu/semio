export function createCoverageController({ onUpdate, WorkerClass = globalThis.Worker }) {
  let worker,
    generation = 0,
    cache = new Map(),
    current;
  function cancel() {
    generation++;
    if (worker) {
      worker.terminate();
      worker = undefined;
    }
    if (current?.status === "running") {
      current = { ...current, status: "cancelled" };
      onUpdate(current);
    }
  }
  function start(scene, sourceId, grid) {
    cancel();
    const key = JSON.stringify([scene.room, scene.sources.find((s) => s.id === sourceId), grid]),
      id = ++generation;
    if (cache.has(key)) {
      current = { ...cache.get(key), status: "done" };
      onUpdate(current);
      return;
    }
    current = { key, grid, rows: Array(grid.rows).fill(null), status: "running" };
    onUpdate(current);
    try {
      worker = new WorkerClass(new URL("./coverage.worker.js", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }) => {
        if (id !== generation || data.id !== id) return;
        if (data.type === "row") {
          current.rows[data.row] = data.cells;
          onUpdate(current);
        } else if (data.type === "done") {
          current = { ...current, status: "done" };
          cache.set(key, current);
          if (cache.size > 3) cache.delete(cache.keys().next().value);
          worker.terminate();
          worker = undefined;
          onUpdate(current);
        } else if (data.type === "error") {
          current = { ...current, status: "error" };
          worker.terminate();
          worker = undefined;
          onUpdate(current);
        }
      };
      worker.onerror = () => {
        if (id === generation) {
          current = { ...current, status: "error" };
          worker?.terminate();
          worker = undefined;
          onUpdate(current);
        }
      };
      worker.postMessage({ type: "start", id, scene, sourceId, grid });
    } catch {
      worker?.terminate();
      worker = undefined;
      current = { ...current, status: "error" };
      onUpdate(current);
    }
  }
  return {
    start,
    cancel,
    get current() {
      return current;
    },
  };
}

export function coverageCsv(result) {
  if (result?.status !== "done" || result.rows.length !== result.grid.rows || result.rows.some((row) => !Array.isArray(row) || row.length !== result.grid.columns)) throw new Error("Coverage grid is incomplete.");
  const rows = [
    ["x (m)", "y (m)", "height (m)", "direct level (dB re unit source at 1 m)", "DRR (dB)", "C50 (dB)"],
    ...result.rows.flatMap((row) => row.map((cell) => [cell.x, cell.y, result.grid.height, cell.relativeDirectLevel, cell.directToReverberant, cell.clarity50])),
  ];
  return rows.map((row) => row.map((value) => '"' + (Number.isFinite(value) || typeof value === "string" ? String(value).replaceAll('"', '""') : "") + '"').join(",")).join("\r\n");
}
