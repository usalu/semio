import assert from "node:assert/strict";
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { verifyNativeGisArtifact } from "./native-gis-artifact-smoke.mjs";

const { body, cases } = JSON.parse(await readFile(new URL("./native-gis-artifact-smoke-fixture.json", import.meta.url), "utf8"));
const python = spawnSync(process.platform === "win32" ? "python" : "python3", ["-c", "import base64, hashlib, sys; print(hashlib.sha256(b''.join(base64.b64decode(a, validate=True) for a in sys.argv[1:])).hexdigest())", body.packBase64, body.sprBase64], { encoding: "utf8", timeout: 5000 });
assert.ifError(python.error);
assert.equal(python.status, 0, python.stderr);
const digest = python.stdout.trim();

for (const row of cases) test(row.id, async () => {
  const artifactId = "fixture-" + row.kind;
  const contentStamp = { artifactId, contentSha256: "c".repeat(64), kind: "snapshot-content/v1" };
  const pluginId = "gis";
  const pair = { packBytes: Buffer.from(body.packBase64, "base64").length, sprBytes: Buffer.from(body.sprBase64, "base64").length };
  const sizeBytes = pair.packBytes + pair.sprBytes;
  const kindSchema = row.kind + "/v1";
  const provenance = { artifactId, artifactKind: row.kind, source: "artifact-body", revision: { contentSha256: digest } };
  const envelope = { schema: "semio.mcp.untrusted-content/v1", provenance };
  const created = { status: "SUCCEEDED", artifactId, kind: row.kind, pluginId, contentStamp, sizeBytes };
  const opened = { artifactId, artifactKind: row.kind, kind: kindSchema, sessionDocument: { pluginId }, contentStamp, sizeBytes };
  const snapshot = { artifactId, ...pair, untrusted: { ...envelope, content: { ...body } } };
  const validated = { artifactId, schema: kindSchema, validation: "canonical-pair", valid: true, untrusted: { ...envelope, content: { diagnostics: [] } } };
  const finalOpen = { ...opened };
  switch (row.mutation) {
    case "kind": opened.artifactKind = "s.gis.unexpected"; break;
    case "size": snapshot.packBytes += 1; break;
    case "bytes": snapshot.untrusted.content.packBase64 = "R0lTLWJvZHk="; break;
    case "envelope": delete snapshot.untrusted; break;
    case "invalid": validated.valid = false; break;
    case "validation-digest": validated.untrusted.provenance = { ...provenance, revision: { contentSha256: "0".repeat(64) } }; break;
    case "changed-head": finalOpen.contentStamp = { ...contentStamp, contentSha256: "d".repeat(64) }; break;
  }
  const plan = [
    ["artifact_create", { artifactId, kind: row.kind }, created],
    ["artifact_open", { artifactId }, opened],
    ["artifact_snapshot", { artifactId, contentStamp }, snapshot],
    ["artifact_validate", { artifactId }, validated],
    ["artifact_open", { artifactId }, finalOpen],
  ];
  let cursor = 0;
  const run = verifyNativeGisArtifact(async (tool, args) => {
    const expected = plan[cursor++];
    assert.deepEqual([tool, args], expected.slice(0, 2));
    return expected[2];
  }, row.kind, artifactId);
  if (!row.pass) return assert.rejects(run, assert.AssertionError);
  const result = await run;
  assert.deepEqual(result, { contentStamp, contentSha256: digest, ...pair });
  assert.equal(cursor, plan.length);
});
