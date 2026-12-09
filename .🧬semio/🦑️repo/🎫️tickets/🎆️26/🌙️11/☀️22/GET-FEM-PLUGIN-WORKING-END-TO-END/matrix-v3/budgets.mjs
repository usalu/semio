/** ⏱️ Latency budgets of the v3 matrix: first-effect budget per check (ms), the SLOW verdict and its row fields. Pure UI 300 ms, edits 1500 ms, solves and example switches explicit. */
export const BUDGET_MS = { viewer: 300, shell: 300, selection: 300, utilities: 300, tree: 300, camera: 500, windows: 500, settings: 600, playback: 500, language: 1500, inspection: 1500, delete: 1500, history: 1500, actions: 1500, clipboard: 1500, roles: 1500, results: 1500, "import-export": 5000, examples: 30000 };
export const DEFAULT_BUDGET_MS = 300;

/** 🎞️ First camera response budget (ms) of a wheel or drag, measured in page from the input event to the first large-canvas draw submitted by the app (the paint, which runs inside the animation frame that follows the input). */
export const CAMERA_FRAME_BUDGET_MS = 50;

/** 🧈 Longest gap (ms) between two animation frames while a camera drag runs; a long main-thread block inside a gesture breaks it. */
export const CAMERA_JANK_MS = 100;

/** ⏳️ Longest main-thread task (ms) allowed while a camera drag runs. */
export const CAMERA_LONG_TASK_MS = 50;
export const budgetOf = check => check.interactiveMs ?? BUDGET_MS[check.area] ?? DEFAULT_BUDGET_MS;
export const settleBudgetOf = check => check.settleBudgetMs ?? null;

/** 🐢 Applies the budgets to a finished result: a correct result over budget becomes SLOW (pass false, counts as failure). Returns the row fields. */
export function judge(check, res, measured) {
  const budget = budgetOf(check), settleBudget = settleBudgetOf(check);
  const effectMs = res.effectMs ?? measured ?? null, settleMs = res.settleMs ?? null;
  const fields = { interactiveMs: budget, effectMs, settleMs, settleBudgetMs: settleBudget };
  if (res.pass !== true) return { ...fields, status: res.pass === null ? "SKIP" : "FAIL" };
  const slow = [];
  if (effectMs !== null && effectMs > budget) slow.push(`first effect ${effectMs} ms > budget ${budget} ms`);
  if (settleBudget !== null && settleMs !== null && settleMs > settleBudget) slow.push(`settled after ${settleMs} ms > budget ${settleBudget} ms`);
  if (slow.length) return { ...fields, status: "SLOW", slow: slow.join("; ") };
  return { ...fields, status: "PASS", unmeasured: effectMs === null && !check.static };
}
