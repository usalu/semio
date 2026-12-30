import assert from "node:assert/strict";
import { createHash } from "node:crypto";

/** 🪪️ Reads the site identity from the same manifest bytes that were fingerprinted. */
export function nativeSiteIdentityForStartup(inventory, release) {
  assert.ok(inventory.site, "Startup diagnostics require a native Pages site");
  const actual = createHash("sha256").update(inventory.metadata).digest("hex");
  const captured = release.files.find(file => file.path === inventory.file);
  assert.equal(actual, captured?.sha256, "The native Pages manifest changed before startup diagnostics");
  const site = JSON.parse(inventory.metadata).site;
  assert.match(site, /^[0-9a-f]{16}$/u, "Invalid native Pages site identity");
  return site;
}

/** 📈️ Records observed worker milestones and main-thread long tasks in the isolated Pages browser. */
export function installPagesStartupProbe() {
  const phaseNames = new Set(["module-fetch", "module-ready", "actor-ready"]);
  const probe = { longTasks: null, workerObservationAvailable: typeof Worker === "function", workers: 0, workerMilestones: [], droppedMilestones: 0 };
  Object.defineProperty(globalThis, "sourcingSmokeStartup", { value: probe });
  if (typeof PerformanceObserver === "function" && PerformanceObserver.supportedEntryTypes.includes("longtask")) {
    const totals = { count: 0, milliseconds: 0, maximumMilliseconds: 0 };
    probe.longTasks = totals;
    new PerformanceObserver(list => {
      for (const entry of list.getEntries()) {
        totals.count++;
        totals.milliseconds += entry.duration;
        totals.maximumMilliseconds = Math.max(totals.maximumMilliseconds, entry.duration);
      }
    }).observe({ type: "longtask", buffered: true });
  }
  if (!probe.workerObservationAvailable) return;
  globalThis.Worker = new Proxy(Worker, {
    construct(target, args, newTarget) {
      const worker = Reflect.construct(target, args, newTarget), workerNumber = ++probe.workers;
      worker.addEventListener("message", ({ data }) => {
        const phase = data?.kind === "core-module" ? data.kind : data?.kind === "heartbeat" && phaseNames.has(data.phase) ? data.phase : null;
        if (phase === null) return;
        if (probe.workerMilestones.length >= 128) {
          probe.droppedMilestones++;
          return;
        }
        const core = phase === "core-module" ? { core: typeof data.url === "string" ? data.url : null,
          actor: typeof data.actorId === "string" ? data.actorId : null,
          generation: typeof data.activationGeneration === "bigint" ? String(data.activationGeneration) : null } : {};
        probe.workerMilestones.push({ phase, worker: workerNumber, observedMilliseconds: Math.round(performance.now()), ...core });
      });
      return worker;
    },
  });
}

/** ⏱️ Keeps a bounded sample of opt-in core timing messages without combining worker clocks. */
export function createCoreStartupProbe() {
  const events = [];
  let droppedEvents = 0;
  return {
    observe(text, source) {
      if (typeof text !== "string" || text.length > 2048) return;
      const match = /^\[semio:core-startup\] (compile-start|compile-end|instance-start|instance-end) (\S[^\r\n]*?) (\d+(?:\.\d+)?)$/u.exec(text);
      if (!match) return;
      const [, phase, target, time] = match;
      const workerMilliseconds = Number(time);
      if (!Number.isFinite(workerMilliseconds)) return;
      if (events.length === 128) {
        droppedEvents++;
        return;
      }
      events.push({ phase, target, workerMilliseconds, source: source || null });
    },
    snapshot() {
      return { available: events.length > 0, events: events.map(row => ({ ...row })), droppedEvents };
    },
  };
}
