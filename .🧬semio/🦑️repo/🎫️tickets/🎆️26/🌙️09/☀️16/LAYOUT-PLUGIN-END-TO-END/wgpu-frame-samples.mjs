/** 🧭 Collects the latest completed-output owner samples without changing frame scheduling. */
export function collectFrameOwnerSamples(lines) {
  const samples = [];
  const pattern = /\[TRACE\] frame owner sample tick=(\d+) generation=(\d+) demand=(\S+) live-build=(true|false) deferred=(true|false) applies=(true|false) awaiting-runtime=(true|false) gate=\[(.*)\]$/u;
  for (const line of lines) {
    const match = typeof line.text === "string" ? pattern.exec(line.text) : null;
    if (!match) continue;
    const [, tick, generation, demand, liveBuild, deferred, applies, awaitingRuntime, gate] = match;
    samples.push({ t: line.t, tick, generation, demand, liveBuild: liveBuild === "true", deferred: deferred === "true", applies: applies === "true", awaitingRuntime: awaitingRuntime === "true", gate });
    if (samples.length > 64) samples.shift();
  }
  return samples;
}
