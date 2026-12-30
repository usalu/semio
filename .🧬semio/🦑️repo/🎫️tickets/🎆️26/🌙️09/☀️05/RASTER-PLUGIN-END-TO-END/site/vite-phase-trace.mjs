import { createHash } from "node:crypto";

export function createVitePhaseTrace(emit = event => console.log("RASTER_VITE_TRACE " + JSON.stringify(event))) {
  const started = performance.now();
  let active = 0, events = 0, omitted = 0;
  const sample = (phase, fields = {}) => {
    if (events >= 128 && phase !== "parent-close" && phase !== "build-complete") { omitted++; return; }
    events++;
    const memory = process.memoryUsage();
    const mib = value => Math.round(value / 1048576);
    emit({ phase, elapsedMs: Math.round(performance.now() - started), workersActive: active, rssMiB: mib(memory.rss), heapMiB: mib(memory.heapUsed), externalMiB: mib(memory.external), arrayMiB: mib(memory.arrayBuffers), peakRssMiB: Math.round(process.resourceUsage().maxRSS / 1024), ...fields, ...(["parent-close", "build-complete"].includes(phase) ? { omitted } : {}) });
  };
  const parent = {
    name: "raster-phase-parent",
    buildStart() { sample("parent-start"); },
    buildEnd() { sample("parent-end"); },
    renderStart() { sample("parent-render"); },
    writeBundle() { sample("parent-write"); },
    closeBundle() { sample("parent-close"); },
  };
  const workers = previous => () => {
    const existing = typeof previous === "function" ? [previous()] : previous ?? [];
    let worker = "unknown", modules = 0, open = false;
    return [...existing, {
      name: "raster-phase-worker",
      configResolved(config) {
        const input = config.bundleChain?.at(-1);
        if (input) worker = createHash("sha256").update(input).digest("hex").slice(0, 12);
      },
      buildStart() { open = true; active++; sample("worker-start", { worker }); },
      moduleParsed() { modules++; },
      buildEnd(error) { sample("worker-end", { worker, modules, failed: Boolean(error) }); },
      closeBundle() { if (open) { open = false; active--; } sample("worker-close", { worker, modules }); },
    }];
  };
  return { parent, workers, mark: sample };
}
