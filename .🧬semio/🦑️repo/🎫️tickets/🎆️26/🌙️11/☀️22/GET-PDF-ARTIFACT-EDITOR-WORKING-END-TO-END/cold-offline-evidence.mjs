const hex = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
const present = value => typeof value === "string" && value.length > 0;
const steps = ["seal-verified", "online-start", "online-canary", "online-release", "document-checkpoint", "online-browser-exited", "server-stopped", "host-canary-refused", "cold-browser-start", "context-offline", "browser-canary-refused", "cold-navigation", "offline-release", "document-restored", "offline-edit", "offline-save", "offline-browser-exited"];
const onlineMarkers = ["ColdOfflineBase", "First durable edit"], offlineMarkers = [...onlineMarkers, "Second offline edit"];
const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);
const fail = (category, reason) => ({ pass: false, category, reason });

/** 🧊️ Refuses incomplete or mismatched release, origin isolation, document and reader evidence. */
export function assessColdOffline(value) {
  if (!value || !hex(value.seal?.generation) || !hex(value.seal?.siteSha256)) return fail("precondition", "verified-release-seal-missing");
  if (!value.onlineRelease || !value.offlineRelease) return fail("precondition", "generation-witness-missing");
  if (!value.network || value.network.scope !== "owned-loopback-origin" || value.network.protocol !== "cold-origin-canary/v1") return fail("precondition", "origin-isolation-witness-missing");
  if (!value.before || !value.restored || !value.after) return fail("precondition", "document-custody-witness-missing");
  if (!same(value.events, steps)) return fail("failure", "invalid-phase-order");
  if (!value.onlineRelease.controlled || !value.offlineRelease.controlled || value.onlineRelease.state !== "ready" || value.offlineRelease.state !== "ready" ||
      value.onlineRelease.generation !== value.seal.generation || value.offlineRelease.generation !== value.seal.generation ||
      value.onlineRelease.clientPin !== value.seal.generation || value.offlineRelease.clientPin !== value.seal.generation) return fail("failure", "wrong-or-unready-generation");
  if (!present(value.process?.profile) || !present(value.process?.first) || !present(value.process?.second) ||
      value.process.first === value.process.second || value.process.firstExited !== true || value.process.secondExited !== true || value.process.sameProfile !== true) return fail("failure", "browser-restart-not-proven");
  if (value.network.onlineHostCanary !== true || value.network.onlineBrowserCanary !== true || value.network.serverStopped !== true ||
      value.network.offlineHostRefused !== true || value.network.offlineBrowserRefused !== true || value.network.nonceFresh !== true ||
      value.network.noStore !== true || value.network.offlineBeforeNavigation !== true) return fail("failure", "loopback-origin-not-proven-offline");
  if (!present(value.before.id) || !present(value.before.revision) || !hex(value.before.archiveSha256) ||
      value.restored.id !== value.before.id || value.restored.revision !== value.before.revision || value.restored.archiveSha256 !== value.before.archiveSha256 ||
      value.after.id !== value.before.id || !present(value.after.revision) || value.after.revision === value.before.revision ||
      value.after.parentRevision !== value.before.revision || !hex(value.after.archiveSha256)) return fail("failure", "document-custody-mismatch");
  for (const [phase, markers] of [["online", onlineMarkers], ["offline", offlineMarkers]]) {
    const result = value.readers?.[phase];
    if (!result || result.stage !== phase || !["mupdf", "pypdf"].every(name => result.readers?.[name]?.pages === 1 && same(result.readers[name].markers, markers))) return fail("failure", "independent-pdf-reader-mismatch");
  }
  if (value.onlineFilename !== "cold-offline.pdf" || value.offlineFilename !== "cold-offline.pdf") return fail("failure", "save-filename-mismatch");
  if (value.error || value.closeError || value.faults !== 0 || value.droppedEvidence !== 0) return fail("failure", "browser-or-evidence-fault");
  return { pass: true, category: "pass", reason: "pinned-origin-offline-restore-and-save" };
}
