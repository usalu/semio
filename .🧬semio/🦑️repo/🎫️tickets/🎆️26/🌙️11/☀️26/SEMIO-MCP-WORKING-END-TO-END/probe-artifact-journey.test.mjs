import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
import { runProbeArtifact } from "./probe-artifact-journey.mjs";

const fixture = JSON.parse(readFileSync(new URL("./probe-artifact-cases.json", import.meta.url), "utf8"));
function fake(name) {
  const artifactId = "probe-artifact-example", kind = "os.agent.probe/v1", initial = {note: "initial-content-canary"};
  const stamp = {kind: "snapshot-content/v1", artifactId, contentSha256: fixture.sha256};
  const pack = Buffer.from(fixture.pack), spr = Buffer.from(name === "missing-initial" ? "journal:empty" : fixture.spr);
  const snapshot = {artifactId, contentStamp: name === "wrong-hash" ? {...stamp, contentSha256: "f".repeat(64)} : stamp, packBytes: name === "wrong-bytes" ? 5 : pack.length, sprBytes: spr.length, untrusted: {content: {packBase64: pack.toString("base64"), sprBase64: spr.toString("base64")}}};
  let creates = 0, snapshots = 0;
  return async (tool, args) => {
    if (tool === "artifact_create") {
      assert.deepEqual(args, {artifactId, kind, initial});
      if (++creates === 1 || name === "duplicate-accepted") return {structuredContent: {artifactId, kind, status: "SUCCEEDED", contentStamp: stamp}};
      return {isError: true, structuredContent: {code: "PRECONDITION_FAILED"}};
    }
    if (tool === "artifact_open") {
      if (args.artifactId !== artifactId) return name === "missing-accepted" ? {structuredContent: {}} : {isError: true, structuredContent: {code: "NOT_FOUND"}};
      return {structuredContent: {artifactId, kind, artifactKind: name === "wrong-open-kind" ? "other" : kind, contentStamp: stamp, sizeBytes: pack.length + spr.length}};
    }
    if (tool === "artifact_snapshot") {
      snapshots++;
      if (snapshots === 3) return name === "mismatch-accepted" ? {structuredContent: snapshot} : {isError: true, structuredContent: {code: "PRECONDITION_FAILED"}};
      return {structuredContent: name === "changed-snapshot" && snapshots === 2 ? {...snapshot, packBytes: 99} : snapshot};
    }
    if (tool === "artifact_validate") return {structuredContent: {artifactId, schema: kind, validation: "canonical-pair", valid: name !== "invalid-pair", untrusted: {content: {diagnostics: []}}}};
    throw new Error(`unexpected tool ${tool}`);
  };
}
for (const row of fixture.cases) test(row.name, async () => {
  if (!row.pass) return assert.rejects(runProbeArtifact("example", fake(row.name)));
  const result = await runProbeArtifact("example", fake(row.name));
  assert.equal(result.journey, "probe-artifact");
  assert.deepEqual(result.evidence.map(item => item.tool), ["artifact_create", "artifact_open", "artifact_create", "artifact_open", "artifact_snapshot", "artifact_snapshot", "artifact_snapshot", "artifact_validate"]);
  assert.equal(result.evidence[0].arguments.artifactId, result.artifactId);
});
