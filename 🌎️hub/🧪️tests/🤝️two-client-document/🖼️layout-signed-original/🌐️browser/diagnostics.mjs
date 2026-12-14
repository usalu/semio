/** 🔒️ Keeps untrusted browser failure details out of persisted diagnostics. */
export function safeSignedJourneyFailureV1(_failure, aborted) {
  return new Error(aborted ? "Signed Layout browser journey cancelled" : "Signed Layout browser journey failed");
}

/** 🔒️ Closes the browser without exposing untrusted transport errors. */
export async function closeSignedJourneyBrowserV1(closing) {
  try { await closing; } catch { throw new Error("Signed Layout browser close failed"); }
}
