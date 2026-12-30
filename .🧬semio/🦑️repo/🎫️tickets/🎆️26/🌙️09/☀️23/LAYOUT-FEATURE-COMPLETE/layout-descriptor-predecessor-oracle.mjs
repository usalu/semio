/** 🔑️ Exercises exact historical evidence separately from current executable request admission. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";

const emitter = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter");
const handoff = await import(emitter + "/🤝️release-handoff/🟦️.ts");
const schema = JSON.parse(await readFile(emitter + "/🤝️release-handoff/🧬️schema/🔣️.json", "utf8"));
const law = JSON.parse(await readFile(new URL("layout-descriptor-predecessor.json", import.meta.url), "utf8"));
const validate = new Ajv({ strict: false }).compile({ ...schema.definitions.Reply, definitions: schema.definitions });
const alternate = process.platform === "linux" ? "darwin" : "linux";
const request = { version: 1, id: law.nonce, platform: process.platform, callerSha256: "a".repeat(64) };
const evidence = { version: 1, mode: "release", platform: process.platform, binarySha256: "b".repeat(64), receiptSha256: "c".repeat(64), indexSha256: "d".repeat(64) };
const allows = fn => { try { fn(); return true; } catch { return false; } };
for (const row of law.cases) {
  const reply = { request: { ...request }, evidence: { ...evidence } };
  if (row.mutation === "caller") reply.request.callerSha256 = "f".repeat(64);
  if (row.mutation === "nonce") reply.request.id = law.foreignNonce;
  if (row.mutation === "platform") reply.request.platform = reply.evidence.platform = alternate;
  if (row.mutation === "evidence-platform") reply.evidence.platform = alternate;
  if (row.mutation === "unknown") reply.authority = "unissued";
  if (row.mutation === "digest") reply.evidence.binarySha256 = "invalid";
  assert.equal(validate(reply), row.shape, row.id);
  assert.equal(allows(() => handoff.readDescriptorEmitterPredecessorReplyV1(reply, law.nonce)), row.predecessor, row.id);
  assert.equal(allows(() => handoff.readDescriptorEmitterReleaseReplyV1(reply, request)), row.direct, row.id);
}
const root = resolve(".cache/b/p/m");
assert.deepEqual(handoff.descriptorEmitterPredecessorArtifactRequestV1(root, law.nonce), handoff.descriptorEmitterReleaseArtifactRequestV1(root, request));
assert.throws(() => handoff.descriptorEmitterPredecessorArtifactRequestV1(root, "../escape"), /nonce/);
console.log("AJV wire shape and release predecessor authority match all seven cases.");
