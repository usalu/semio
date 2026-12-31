import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";

/** 🚦️ Keeps a refused current archive visibly unsaved while preserving the worker's original status. */
export function shownSyncStatusV1(status: ArtifactSyncStatus, tooLarge = false): ArtifactSyncStatus {
  return tooLarge ? { ...status, persisted: false, writeFailure: { code: "document-too-large" } } : status;
}
