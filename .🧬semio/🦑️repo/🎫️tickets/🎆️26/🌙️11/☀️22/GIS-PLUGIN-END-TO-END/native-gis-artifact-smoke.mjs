import assert from "node:assert/strict";
import { createHash } from "node:crypto";

function envelopeDigest(reply, artifactId, artifactKind) {
  assert.equal(reply.artifactId, artifactId);
  const envelope = reply.untrusted;
  assert.equal(envelope?.schema, "semio.mcp.untrusted-content/v1");
  const provenance = envelope.provenance;
  assert.equal(provenance?.artifactId, artifactId);
  assert.equal(provenance.artifactKind, artifactKind);
  assert.equal(provenance.source, "artifact-body");
  assert.match(provenance.revision?.contentSha256 ?? "", /^[a-f0-9]{64}$/);
  return provenance.revision.contentSha256;
}

function readPairMember(base64, byteLength) {
  assert(typeof base64 === "string" && base64.length > 0, "Snapshot must carry the canonical pair");
  const bytes = Buffer.from(base64, "base64");
  assert(bytes.length > 0);
  assert.equal(bytes.length, byteLength);
  assert.equal(bytes.toString("base64"), base64);
  return bytes;
}

export async function verifyNativeGisArtifact(call, artifactKind, artifactId) {
  const created = await call("artifact_create", { artifactId, kind: artifactKind });
  assert.equal(created.status, "SUCCEEDED", JSON.stringify({ status: created.status, retryable: created.retryable, error: created.error }));
  assert.equal(created.artifactId, artifactId);
  assert.equal(created.kind, artifactKind);
  assert.equal(created.pluginId, "gis");

  const opened = await call("artifact_open", { artifactId });
  assert.equal(opened.artifactId, artifactId);
  assert.equal(opened.artifactKind, artifactKind);
  assert.equal(opened.sessionDocument?.pluginId, "gis");
  assert.equal(opened.contentStamp?.kind, "snapshot-content/v1");
  assert.equal(opened.contentStamp.artifactId, artifactId);
  assert.deepEqual(opened.contentStamp, created.contentStamp);

  const snapshot = await call("artifact_snapshot", { artifactId, contentStamp: opened.contentStamp });
  const contentSha256 = envelopeDigest(snapshot, artifactId, artifactKind);
  const { packBase64, sprBase64 } = snapshot.untrusted.content;
  const pack = readPairMember(packBase64, snapshot.packBytes);
  const spr = readPairMember(sprBase64, snapshot.sprBytes);
  assert.equal(opened.sizeBytes, pack.length + spr.length);
  assert.equal(created.sizeBytes, opened.sizeBytes);
  assert.equal(createHash("sha256").update(pack).update(spr).digest("hex"), contentSha256);

  const validated = await call("artifact_validate", { artifactId });
  assert.equal(validated.validation, "canonical-pair");
  assert.equal(validated.valid, true);
  assert.equal(validated.schema, opened.kind);
  assert.equal(envelopeDigest(validated, artifactId, artifactKind), contentSha256);

  const after = await call("artifact_open", { artifactId });
  assert.equal(after.artifactId, artifactId);
  assert.equal(after.artifactKind, artifactKind);
  assert.equal(after.sizeBytes, opened.sizeBytes);
  assert.deepEqual(after.contentStamp, opened.contentStamp);
  return { contentStamp: opened.contentStamp, contentSha256, packBytes: pack.length, sprBytes: spr.length };
}
