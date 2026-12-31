import { csvIdentifier } from "./csv.mjs";
import { MAX_SPECULAR_ORDER, MIN_SPECULAR_ORDER, specularPairAvailable, specularPathCount } from "./specular-analysis.mjs";

export { specularPairAvailable };

export function createSpecularController({ onUpdate, WorkerClass = globalThis.Worker }) {
  let worker, current;

  function update(next) {
    current = next;
    onUpdate(next);
  }

  function stop() {
    worker?.terminate();
    worker = undefined;
  }

  function cancel() {
    if (current?.status !== "running") return;
    stop();
    update({ ...current, status: "cancelled" });
  }

  function clear() {
    stop();
    if (current) update(undefined);
  }

  function start(scene, sourceId, receiverId, maxOrder) {
    stop();
    const fail = (error) => update({ status: "error", completed: 0, total: 0, error });
    if (!Number.isInteger(maxOrder) || maxOrder < MIN_SPECULAR_ORDER || maxOrder > MAX_SPECULAR_ORDER) return fail("order");
    if (!specularPairAvailable(scene, sourceId, receiverId)) return fail("interior");
    if (!WorkerClass) return fail("unavailable");
    const total = specularPathCount(maxOrder);
    update({ status: "running", completed: 0, total });

    try {
      const session = new WorkerClass(new URL("./specular.worker.js", import.meta.url), { type: "module" });
      worker = session;
      session.onmessage = ({ data }) => {
        if (worker !== session) return;
        if (data.error) {
          stop();
          fail(data.error);
        } else if (data.result) {
          stop();
          update({ status: "complete", completed: total, total, result: data.result });
        } else {
          update({ status: "running", completed: data.completed, total });
        }
      };
      session.onerror = () => {
        if (worker !== session) return;
        stop();
        fail("failed");
      };
      session.postMessage({ scene, sourceId, receiverId, maxOrder });
    } catch {
      stop();
      fail("failed");
    }
  }

  return { start, cancel, clear, value: () => current };
}

export function exportSpecularCsv(result) {
  const identity = [
    result.model, csvIdentifier(result.sourceId), csvIdentifier(result.receiverId), result.maxOrder, result.pathCount,
  ];
  const scaled = (value, factor) => value === null ? null : value * factor;
  const rows = [
    ["model", "source", "listener", "max reflection order", "image paths", "band", "frequency (Hz)", "C50 (dB)", "C80 (dB)", "D50 (%)", "DRR (dB)", "Ts (ms)"],
    ...[result.broadband, ...result.bands].map((band) => [
      ...identity, band.frequency == null ? "broadband" : "octave", band.frequency, band.clarity50, band.clarity80, scaled(band.definition50, 100),
      band.directToReverberant, scaled(band.centreTime, 1000),
    ]),
  ];
  const cell = (value) => {
    const text = String(value ?? "");
    return /[",\r\n]/.test(text) ? '"' + text.replaceAll('"', '""') + '"' : text;
  };
  return rows.map((row) => row.map(cell).join(",")).join("\r\n") + "\r\n";
}
