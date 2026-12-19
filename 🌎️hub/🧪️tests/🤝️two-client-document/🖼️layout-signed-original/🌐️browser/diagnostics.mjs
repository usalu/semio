/** 🔒️ Keeps untrusted browser failure details out of persisted diagnostics. */
const STAGES = new Set(["startup", "picker", "svg", "png", "pdf", "package", "package-custody", "reopen"]);
export function safeSignedJourneyFailureV1(_failure, aborted, stage) {
  const message = aborted ? "Signed Layout browser journey cancelled" : "Signed Layout browser journey failed";
  return new Error(STAGES.has(stage) ? message + " at " + stage : message);
}

/** 🔒️ Closes the browser without exposing untrusted transport errors. */
export async function closeSignedJourneyBrowserV1(closing, primaryFailure = false) {
  try { await closing; } catch { if (!primaryFailure) throw new Error("Signed Layout browser close failed"); }
}
