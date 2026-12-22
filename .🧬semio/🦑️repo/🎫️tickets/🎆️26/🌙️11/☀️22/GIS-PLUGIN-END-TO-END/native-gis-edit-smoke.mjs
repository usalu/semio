import assert from "node:assert/strict";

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
