/** ⏱️ Latency budgets of the v3 matrix: first-effect budget per check (ms), the SLOW verdict and its row fields. Pure UI 300 ms, edits 1500 ms, solves and example switches explicit. */
export const BUDGET_MS = { viewer: 300, shell: 300, selection: 300, utilities: 300, tree: 300, camera: 500, windows: 500, settings: 600, playback: 500, language: 1500, inspection: 1500, delete: 1500, history: 1500, actions: 1500, clipboard: 1500, roles: 1500, results: 1500, "import-export": 5000, examples: 30000 };
export const DEFAULT_BUDGET_MS = 300;

/** 🎞️ First camera response budget (ms) of a wheel or drag, measured in page from the input event to the first large-canvas draw submitted by the app (the paint, which runs inside the animation frame that follows the input). */
export const CAMERA_FRAME_BUDGET_MS = 50;

/** 🎢️ 95th percentile of the animation frame gaps (ms) allowed while a camera drag runs; one slow frame is browser or software GL noise, a sustained one is the app. */
export const CAMERA_P95_MS = 80;

/** 🛑️ Hard stop (ms) for any single frame gap during a camera drag, generous for headless software GL (its commit blocks the main thread outside any app code). */
export const CAMERA_STALL_MS = 250;

/** ⏳️ Longest script time (ms) inside one animation frame allowed while a camera drag runs; browser commit and GL time is not counted, only app code (long-animation-frame script durations). */
export const CAMERA_LONG_TASK_MS = 50;
export const budgetOf = check => check.interactiveMs ?? BUDGET_MS[check.area] ?? DEFAULT_BUDGET_MS;
export const settleBudgetOf = check => check.settleBudgetMs ?? null;

/** 🐢 Applies the budgets to a finished result: a correct result over budget becomes SLOW (pass false, counts as failure). Returns the row fields. `step` names the interaction step that produced the gating effect (the max over steps stays the gate). */
export function judge(check, res, measured, step = null) {
  const budget = budgetOf(check), settleBudget = settleBudgetOf(check);
  const effectMs = res.effectMs ?? measured ?? null, settleMs = res.settleMs ?? null;
  const fields = { interactiveMs: budget, effectMs, settleMs, settleBudgetMs: settleBudget };
  if (res.pass !== true) return { ...fields, status: res.pass === null ? "SKIP" : "FAIL" };
  const slow = [];
  if (effectMs !== null && effectMs > budget) slow.push(`first effect ${effectMs} ms > budget ${budget} ms${step ? ` (step: ${step})` : ""}`);
  if (settleBudget !== null && settleMs !== null && settleMs > settleBudget) slow.push(`settled after ${settleMs} ms > budget ${settleBudget} ms`);
  if (slow.length) return { ...fields, status: "SLOW", slow: slow.join("; ") };
  return { ...fields, status: "PASS", unmeasured: effectMs === null && !check.static };
}

/** 🏠️ Measured browser wall time (ms) of one House static solve in headless Chromium (ws30-house.mjs, 2026-12-15: load to settled caption, 21 754 nodes, 65 073 DOFs, 245 s). Every House wait derives from it. */
export const HOUSE_SOLVE_MEASURED_MS = 245000;

/** ⏳️ The wait (ms) a row gives one House solve: twice the measurement, so machine load never fails a correct solve while a real regression still does. */
export const HOUSE_SOLVE_WAIT_MS = 2 * HOUSE_SOLVE_MEASURED_MS;

/** 🪜️ Measured browser wall time (ms) of the 3D Demo adaptive loop (target error 1 %, 2 iterations, enable to stop reason; ws30-adaptive3d.mjs, 2026-12-15, build with ws31 to ws35: 417, 3 987 and 68 544 elements: 346 s by probe and 413 s in the row, the slower one is used; the build before ws35 took 342 s). The 2D loop takes 3.5 s. */
export const ADAPTIVE_3D_MEASURED_MS = 413000;

/** ⏳️ The wait (ms) a row gives the adaptive loop of one app: twice the measurement in 3D, a generous 60 s in 2D (measured 3.5 s). */
export const adaptiveWaitMs = dim => dim === 3 ? 2 * ADAPTIVE_3D_MEASURED_MS : 60000;
