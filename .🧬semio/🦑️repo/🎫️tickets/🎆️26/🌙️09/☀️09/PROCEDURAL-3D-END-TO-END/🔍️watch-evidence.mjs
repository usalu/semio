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
export function reactEvidence(id, directory, summary, hover, started, modified, now) {
  return started?.id === id && Number.isFinite(started.started) && Number.isFinite(started.deadline) && now <= started.deadline && modified >= started.started && directory.startsWith(`probe-canonical-react-${id}-`) && summary?.label === `canonical-react-${id}` && summary.ok === true && hover?.graphToPreview === true && hover?.previewToGraph === true && hover?.cleared === true && !hover.error;
}
export function reactJourneyEvidence(rows, examples, generationError) {
  if (generationError || examples.length === 0 || !rows.every(row => row.converged === true)) return false;
  const labels = new Set(rows.map(row => row.label));
  const required = ["boot", "generate-mode", "generate-added", "back-to-edit", "viewer-role"];
  for (const example of ["No example", ...examples]) required.push(`edit:${example}`, `view:${example}`);
  return required.every(label => labels.has(label));
}
export function wgpuEvidence(boot, rows, only) {
  if (!boot?.booted || !Array.isArray(rows) || rows.some(row => row.verdict !== "pass" &&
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

/** 🕰️ Runs one canonical browser check within the caller's remaining deadline. */
export async function runWatchedProbe(deadline, argv, env = {}) {
  if (Date.now() >= deadline) throw Error("Canonical browser deadline expired");
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...argv], {
    stdout: "inherit", stderr: "inherit", env: { ...process.env, ...env },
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
