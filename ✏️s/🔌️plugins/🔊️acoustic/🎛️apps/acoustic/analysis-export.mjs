import { simulate, validateScene } from "./engine.mjs";
import { csvIdentifier } from "./csv.mjs";

const header = ["source", "listener", "frequency (Hz)", "Sabine RT60 (s)", "Eyring RT60 (s)", "distance (m)", "direct arrival (ms)", "EDT (s)", "T20 (s)", "T30 (s)", "C50 (dB)", "C80 (dB)", "Ts (ms)", "D50 (%)", "DRR (dB)", "diffuse tail energy (relative)", "air attenuation (dB/m)"];
const line = row => row.map(value => '"' + String(value).replaceAll('"', '""') + '"').join(",");
function pairRows(pair, bands) {
  const prefix = [csvIdentifier(pair.sourceId), csvIdentifier(pair.receiverId)];
  const times = [pair.distance, pair.direct.delay * 1000];
  const metrics = band => [band.edt ?? "", band.t20 ?? "", band.t30 ?? "", band.clarity50 ?? "", band.clarity80 ?? "", Number.isFinite(band.centreTime) ? band.centreTime * 1000 : "", band.definition50 == null ? "" : band.definition50 * 100, band.directToReverberant ?? ""];
  return [
    [...prefix, "broadband", "", "", ...times, ...metrics(pair), pair.late.reduce((average, band) => average + band.energy / pair.late.length, 0), ""],
    ...pair.metricsByBand.map((band, index) => [...prefix, band.frequency, bands[index].rt60 ?? "", bands[index].eyringRt60 ?? "", ...times, ...metrics(band), pair.late[index].energy, bands[index].airAttenuationDbPerMeter ?? ""]),
  ].map(line);
}
export function analysisCsv(analysis) {
  return [line(header), ...analysis.pairs.flatMap(pair => pairRows(pair, analysis.bands))].join("\r\n");
}
export async function exportAnalysis(scene, onProgress = () => {}, yieldBatch = () => new Promise(resolve => setTimeout(resolve, 0))) {
  const errors = validateScene(scene);
  if (errors.length) throw new RangeError(errors.join("; "));
  const total = scene.sources.length * scene.receivers.length;
  const rows = [line(header)];
  let done = 0;
  for (const source of scene.sources) {
    for (const receiver of scene.receivers) {
      const analysis = simulate({ room: scene.room, sources: [source], receivers: [receiver] });
      rows.push(...pairRows(analysis.pairs[0], analysis.bands));
      onProgress(++done, total);
    }
    if (done < total) await yieldBatch();
  }
  return rows.join("\r\n");
}
export function createAnalysisExportController({ onUpdate, WorkerClass = globalThis.Worker }) {
  let worker, generation = 0, current, sceneKey;
  function retire() {
    generation++;
    const active = worker;
    worker = undefined;
    active?.terminate();
  }
  function cancel() {
    if (current?.status !== "running") return;
    retire();
    current = { ...current, status: "cancelled" };
    onUpdate(current);
  }
  function syncScene(scene) {
    if (current?.status !== "running" && current?.status !== "done") return;
    if (sceneKey === JSON.stringify(scene)) return;
    retire();
    sceneKey = undefined;
    current = { status: "stale" };
    onUpdate(current);
  }
  function start(scene) {
    retire();
    const id = generation;
    sceneKey = JSON.stringify(scene);
    current = { status: "running", done: 0, total: scene.sources.length * scene.receivers.length };
    onUpdate(current);
    if (id !== generation) return;
    try {
      worker = new WorkerClass(new URL("./analysis-export.worker.js", import.meta.url), { type: "module" });
      worker.onmessage = ({ data }) => {
        if (id !== generation || data.id !== id) return;
        if (data.type === "progress") current = { ...current, done: data.done, total: data.total };
        else if (data.type === "done") {
          retire();
          current = { ...current, status: "done", csv: data.csv };
        } else if (data.type === "error") {
          retire();
          current = { ...current, status: "error" };
        } else return;
        onUpdate(current);
      };
      worker.onerror = () => {
        if (id !== generation) return;
        retire();
        current = { ...current, status: "error" };
        onUpdate(current);
      };
      worker.postMessage({ type: "start", id, scene });
    } catch {
      retire();
      current = { ...current, status: "error" };
      onUpdate(current);
    }
  }
  return { start, cancel, syncScene, get current() { return current; } };
}
