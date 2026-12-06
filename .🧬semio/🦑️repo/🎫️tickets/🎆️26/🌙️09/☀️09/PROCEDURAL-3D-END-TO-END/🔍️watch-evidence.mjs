import { ORACLES } from "./🐍️example-oracle.mjs";

/** 🎯️ Validates evidence tied to one explicitly named mounted probe run. */
export function runId(value) {
  if (!value || !/^[A-Za-z0-9_-]{1,64}$/.test(value)) throw Error("SEMIO_PROBE_RUN_ID must be a unique safe run identifier");
  return value;
}
export function deadlineMs(value) {
  const seconds = Number(value ?? 10800);
  if (!Number.isFinite(seconds) || seconds <= 0) throw Error("SEMIO_PROBE_DEADLINE must be positive seconds");
  return seconds * 1000;
}
export function validateReactLease({ owner, root, notBefore, logModified, alive, lease, log, previous }) {
  if (!owner || !root || !Number.isSafeInteger(notBefore) || notBefore <= 0 || !Number.isFinite(logModified) || logModified < notBefore || !alive ||
      lease?.version !== 1 || lease.owner !== owner || lease.variant !== "generation3d" || lease.profile !== "prototype" || lease.state !== "serving" ||
      !Number.isSafeInteger(lease.pid) || lease.pid <= 0 || !Number.isSafeInteger(lease.startedAtMs) || lease.startedAtMs < notBefore) throw Error("Canonical React lease is stale or belongs to another owner");
  const origin = new URL(lease.origin);
  if (origin.protocol !== "http:" || !["127.0.0.1", "0.0.0.0", "[::1]"].includes(origin.hostname) || Number(origin.port) !== lease.port || origin.pathname !== "/" || origin.search || origin.hash || origin.username || origin.password) throw Error("Canonical React lease origin is invalid");
  const lines = log.split(/\r?\n/);
  if (!lines.some(line => line.startsWith(`[dev] instance ${root}: `)) || !lines.includes(`[dev] serving generation3d for agent ${owner} at ${lease.origin}`)) throw Error("Canonical React log does not attest this instance and origin");
  if (previous && ["version", "owner", "variant", "profile", "pid", "port", "origin", "startedAtMs"].some(key => previous[key] !== lease[key])) throw Error("Canonical React lease changed during the probe");
  return lease;
}
export function validateReactInstall(install, activation, owner, route) {
  if (!activation || activation.pluginId !== owner || install?.extensionId !== owner || install.moduleUrl !== route + "🌉️bridge.js" || install.packageHash !== activation.artifactSha256 || install.installedAt !== activation.rebuiltAt) throw Error(`Canonical extension install differs from source activation: ${owner}`);
}
export function reactEvidence(id, directory, summary, hover, started, modified, now) {
  return started?.id === id && started.firstComplete === true && Number.isFinite(started.started) && Number.isFinite(started.deadline) && now <= started.deadline && modified >= started.started && directory.startsWith(`probe-canonical-react-${id}-`) && summary?.label === `canonical-react-${id}` && summary.ok === true && hover?.graphToPreview === true && hover?.previewToGraph === true && hover?.cleared === true && !hover.error;
}
export function reactFixtureDrawnV1({ surfaceRevision, drawRevision, vertices }) {
  return typeof surfaceRevision === "string" && surfaceRevision.length > 0 && surfaceRevision === drawRevision && Number.isFinite(vertices) && vertices > 0;
}

export function reactJourneyEvidence(rows, examples, generationError, failureLines) {
  if (!Array.isArray(failureLines) || failureLines.length || generationError || examples.length === 0 || !rows.every(row => row.converged === true)) return false;
  const labels = new Set(rows.map(row => row.label));
  const required = ["boot", "generate-mode", "generate-added", "back-to-edit", "viewer-role"];
  for (const example of ["No example", ...examples]) required.push(`edit:${example}`, `view:${example}`);
  if (!required.every(label => labels.has(label))) return false;
  return examples.every(example => ["edit", "view"].every(role => {
    const row = rows.find(item => item.label === `${role}:${example}`);
    const surface = role === "edit" ? "window:procedural-preview" : "window:procedural-view-preview";
    return Array.isArray(row?.draws) && row.draws.some(draw => draw.surfaceId === surface && reactFixtureDrawnV1(draw));
  }));
}
export function wgpuEvidence(boot, rows, only, failureLines) {
  if (!Array.isArray(failureLines) || failureLines.length || !boot?.booted || !Array.isArray(rows) || rows.some(row => row.verdict !== "pass" &&
    !(row.label === "world3d:cancel" && row.verdict === "not-observed"))) return false;
  const labels = new Set(rows.filter(row => row.verdict === "pass").map(row => row.label));
  if (only === "boot") return labels.has("boot:edit-editor");
  const examples = Object.keys(ORACLES);
  if (!examples.length) return false;
  const required = ["boot:edit-editor", "edit:box-shell-bidirectional-hover", "world3d:hover",
    "world3d:selection-click", "world3d:wheel-orbit", "generate:enter", "generate:layout",
    "generate:add-generation", "viewer:enter", "viewer:layout"];
  for (const id of examples) required.push(`edit:${id}`, `view:${id}`);
  return required.every(label => labels.has(label));
}

/** 🚨️ Selects browser exceptions and renderer faults for journey acceptance. */
export function journeyFailureLines(lines) {
 return lines.filter(line=>/pageerror|\bpanic(?:ked)?\b|surface fault|faulted/iu.test(line));
}

/** 🧹️ Removes inherited probe controls from a canonical child environment. */
export function probeEnvironment(parent, overrides, isolated) {
  return { ...Object.fromEntries(Object.entries(parent).filter(([key]) => !isolated || !key.startsWith("SEMIO_PROBE_"))), ...overrides };
}

/** 🕰️ Runs one canonical browser check within the caller's remaining deadline. */
export async function runWatchedProbe(deadline, argv, env = {}, isolatedProbeEnv = false) {
  if (Date.now() >= deadline) throw Error("Canonical browser deadline expired");
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...argv], {
    stdout: "inherit", stderr: "inherit", env: probeEnvironment(process.env, env, isolatedProbeEnv),
  });
  const stop = () => child.kill("SIGINT");
  process.once("SIGINT", stop);
  let expired = false;
  const timer = setTimeout(() => {
    expired = true;
    child.kill("SIGTERM");
    setTimeout(() => child.kill("SIGKILL"), 5000).unref();
  }, Math.max(1, deadline - Date.now()));
  try {
    const code = await child.exited;
    return expired ? 1 : code;
  } finally {
    clearTimeout(timer);
    process.removeListener("SIGINT", stop);
  }
}
