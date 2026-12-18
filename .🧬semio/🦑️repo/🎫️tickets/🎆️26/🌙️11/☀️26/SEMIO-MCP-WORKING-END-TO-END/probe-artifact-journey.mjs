import assert from "node:assert/strict";
import { createHash } from "node:crypto";

export async function runProbeArtifact(runId, call) {
  const artifactId = `probe-artifact-${runId}`, kind = "os.agent.probe/v1", initial = {note: "initial-content-canary"};
  const evidence = [];
  const invoke = async (tool, arguments_) => {
    const result = await call(tool, arguments_);
    evidence.push({tool, arguments: arguments_, result});
    return result;
  };
  const success = result => { assert.notEqual(result.isError, true); assert(result.structuredContent); return result.structuredContent; };
  const refusal = (result, code) => { assert.equal(result.isError, true); assert.equal(result.structuredContent?.code, code); };
  const created = success(await invoke("artifact_create", {artifactId, kind, initial}));
  assert.equal(created.status, "SUCCEEDED");
  assert.equal(created.artifactId, artifactId);
  assert.equal(created.kind, kind);
  const opened = success(await invoke("artifact_open", {artifactId}));
  assert.equal(opened.artifactId, artifactId);
  assert.equal(opened.kind, kind);
  assert.equal(opened.artifactKind, kind);
  assert(opened.sizeBytes > 0);
  assert.deepEqual(opened.contentStamp, created.contentStamp);
  refusal(await invoke("artifact_create", {artifactId, kind, initial}), "PRECONDITION_FAILED");
  refusal(await invoke("artifact_open", {artifactId: `${artifactId}-missing`}), "NOT_FOUND");
  const snapshot = success(await invoke("artifact_snapshot", {artifactId}));
  assert.equal(snapshot.artifactId, artifactId);
  assert.deepEqual(snapshot.contentStamp, opened.contentStamp);
  const {packBase64, sprBase64} = snapshot.untrusted.content;
  const decode = value => { assert.equal(typeof value, "string"); const bytes = Buffer.from(value, "base64"); assert.equal(bytes.toString("base64"), value); return bytes; };
  const pack = decode(packBase64), spr = decode(sprBase64);
  assert.equal(snapshot.packBytes, pack.length);
  assert.equal(snapshot.sprBytes, spr.length);
  assert.equal(pack.toString("utf8"), "null");
  assert(spr.includes(Buffer.from(JSON.stringify(initial))));
  const hash = createHash("sha256").update("semio.mcp.snapshot-content/v1\0");
  for (const bytes of [pack, spr]) { const length = Buffer.alloc(8); length.writeBigUInt64BE(BigInt(bytes.length)); hash.update(length).update(bytes); }
  assert.deepEqual(snapshot.contentStamp, {kind: "snapshot-content/v1", artifactId, contentSha256: hash.digest("hex")});
  const matching = success(await invoke("artifact_snapshot", {artifactId, contentStamp: snapshot.contentStamp}));
  assert.deepEqual(matching.contentStamp, snapshot.contentStamp);
  assert.deepEqual(matching.untrusted.content, snapshot.untrusted.content);
  assert.equal(matching.packBytes, pack.length);
  assert.equal(matching.sprBytes, spr.length);
  const digest = snapshot.contentStamp.contentSha256;
  const wrong = {...snapshot.contentStamp, contentSha256: `${digest[0] === "0" ? "1" : "0"}${digest.slice(1)}`};
  refusal(await invoke("artifact_snapshot", {artifactId, contentStamp: wrong}), "PRECONDITION_FAILED");
  const validated = success(await invoke("artifact_validate", {artifactId}));
  assert.equal(validated.artifactId, artifactId);
  assert.equal(validated.schema, kind);
  assert.equal(validated.validation, "canonical-pair");
  assert.equal(validated.valid, true);
  assert(Array.isArray(validated.untrusted?.content?.diagnostics));
  return {journey: "probe-artifact", artifactId, evidence};
}
