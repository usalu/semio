import assert from "node:assert/strict";
import reopenExpectations from "./native-gis-reopen-smoke-fixture.json" with { type: "json" };

/** ✍️ GIS editor commands the disposable smoke commits through `action_invoke`, one per artifact kind. */
export const nativeGisEdits = Object.freeze({
  "s.gis.gismap": { capabilityId: "gis.s.gis.gismap@1/*#editor.cmd.addFeature", input: { collection: "positions", label: "Zurich", lon: 8.5417, lat: 47.3769 } },
  "s.gis.gisterrain": { capabilityId: "gis.s.gis.gisterrain@1/*#editor.cmd.setExaggeration", input: { value: 2 } },
});

/** 🧾️ Commits the kind's editor command, then proves the stored body changed and still validates as a canonical pair. */
export async function verifyNativeGisEdit(call, artifactKind, artifactId, beforeSha256) {
  const { capabilityId, input } = nativeGisEdits[artifactKind];
  const started = Date.now();
  const report = await call("action_invoke", { capabilityId, target: { artifactRef: artifactId }, input, context: { locale: "en", terminology: "native" } });
  const elapsedMilliseconds = Date.now() - started;
  assert.notEqual(report?.status, "FAILED", JSON.stringify(report));
  const snapshot = await call("artifact_snapshot", { artifactId });
  const afterSha256 = snapshot.untrusted?.provenance?.revision?.contentSha256;
  assert.match(afterSha256 ?? "", /^[a-f0-9]{64}$/);
  assert.notEqual(afterSha256, beforeSha256, "The committed edit must change the stored body");
  const validated = await call("artifact_validate", { artifactId });
  assert.equal(validated.valid, true);
  return { capabilityId, elapsedMilliseconds, beforeSha256, afterSha256 };
}

async function positionCount(call, inferenceSchema, artifactId, cancellationId) {
  const inference = await call("inference_run", {
    inferenceSchema, artifactId, pluginId: "gis", revision: 0, documentGeneration: 0, cancellationId, workUnits: 1_000_000, maximumElapsedMilliseconds: 60_000,
    retainedPolicy: { maximumItems: 100_000, maximumCopyBytes: 16_777_216, maximumCapacityBytes: 16_777_216, maximumReleaseBytes: 16_777_216, maximumDepth: 128 },
  });
  assert.equal(inference.status, "SUCCEEDED", JSON.stringify(inference));
  return inference.payload.positionCount;
}

/** 📂️ On a fresh host of the same folder: the stored body is the edited one, and a Map's guest loads it and edits on top of it. */
export async function verifyNativeGisReopen(call, artifactKind, artifactId, editedSha256) {
  const opened = await call("artifact_open", { artifactId });
  assert.equal(opened.artifactKind, artifactKind);
  const snapshot = await call("artifact_snapshot", { artifactId });
  assert.equal(snapshot.untrusted?.provenance?.revision?.contentSha256, editedSha256, "The reopened document must hold the committed edit");
  const { inferenceSchema, positionCounts } = reopenExpectations[artifactKind];
  if (!positionCounts) return { contentSha256: editedSha256 };
  assert.equal(await positionCount(call, inferenceSchema, artifactId, artifactId + "-reopened"), positionCounts.edited, "The reopened Map must count the added feature");
  const again = await verifyNativeGisEdit(call, artifactKind, artifactId, editedSha256);
  assert.equal(await positionCount(call, inferenceSchema, artifactId, artifactId + "-reedited"), positionCounts.editedAfterReopen, "The edit after reopening must keep the earlier one");
  return { contentSha256: editedSha256, editedAfterReopenSha256: again.afterSha256 };
}
