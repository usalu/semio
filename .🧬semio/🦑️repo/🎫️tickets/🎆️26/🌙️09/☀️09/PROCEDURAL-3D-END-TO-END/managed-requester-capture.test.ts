import { describe, expect, it } from "bun:test";
import { selectManagedRequester, verifyRetainedCapture } from "./managed-requester-capture";
import { mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";

const snapshot = "Source snapshot sha256:abcdef123456: 176287 files (2 rounds).";
const artifact = { reason: "compiler-artifact", package_id: "path+file:///snapshot/component#semio-hub-procedural-component@0.1.0", target: { name: "semio_hub_procedural_component", kind: ["cdylib"] }, filenames: ["/cache/wasm32-wasip2/prototype/semio_hub_procedural_component.wasm"] };
const finish = { reason: "build-finished", success: true };
const log = (...rows: unknown[]) => [snapshot, ...rows.map(row => JSON.stringify(row))].join("\n") + "\n";

describe("managed requester capture", () => {
  it("selects one successful target and preserves the snapshot label", () => {
    expect(selectManagedRequester(log(artifact, finish))).toEqual({ snapshot: "abcdef123456", artifact: artifact.filenames[0] });
    expect(selectManagedRequester(log(artifact, finish).replace(snapshot, "Source snapshot sha256:abcdef123456 was taken while others kept editing."))).toEqual({ snapshot: "abcdef123456", artifact: artifact.filenames[0] });
  });
  it("ignores truncated rustc diagnostics while requiring intact Cargo records", () => {
    const progress = ["{\"$message_type\":\"diagnostic\",\"message\":\"unterminated warning", "{\"$message_type\":\"future_incompat\",\"future_incompat_report\":["];
    const mixed = log(artifact, finish).replace(JSON.stringify(finish), [...progress, JSON.stringify(finish)].join("\n"));
    expect(selectManagedRequester(mixed)).toEqual({ snapshot: "abcdef123456", artifact: artifact.filenames[0] });
    expect(() => selectManagedRequester(log(artifact, finish).replace(JSON.stringify(finish), JSON.stringify(finish).slice(0, -1)))).toThrow("Malformed Cargo JSON row");
    const spliced = log(artifact, finish).replace(JSON.stringify(artifact), progress[0] + JSON.stringify(artifact));
    expect(() => selectManagedRequester(spliced)).toThrow("Malformed Cargo JSON row");
  });
  it("refuses incomplete, failed, ambiguous or wrong target output", () => {
    for (const input of [log(artifact), log(artifact, { ...finish, success: false }), log(artifact, artifact, finish), log({ ...artifact, filenames: ["/cache/wasm32-wasip2/release/semio_hub_procedural_component.wasm"] }, finish), log({ ...artifact, package_id: "other" }, finish), log(finish, artifact), log(artifact, finish, { ...finish, success: false }), log(artifact, finish).replace(snapshot, "no snapshot"), log(artifact, finish).trimEnd()]) {
      expect(() => selectManagedRequester(input)).toThrow();
    }
  });
  it("verifies retained bytes and rejects tampering or malformed metadata before resuming", async () => {
    const dir = mkdtempSync(join(import.meta.dir, "🗑️generated", "capture-test-"));
    const raw = join(dir, "semio_hub_procedural_component.wasm");
    const bytes = Buffer.from("synthetic wasm");
    writeFileSync(raw, bytes);
    const metadata = { kind: "managed-requester-raw-v1", label: "test", snapshotPrefix: "abcdef123456", originalArtifact: artifact.filenames[0], logSha256: "a".repeat(64), rawSha256: createHash("sha256").update(bytes).digest("hex"), rawBytes: bytes.length };
    writeFileSync(join(dir, "raw.json"), JSON.stringify(metadata));
    expect((await verifyRetainedCapture(dir, "test")).rawSha256).toBe(metadata.rawSha256);
    writeFileSync(raw, "tampered wasm");
    await expect(verifyRetainedCapture(dir, "test")).rejects.toThrow();
    writeFileSync(join(dir, "raw.json"), JSON.stringify({ ...metadata, label: "other" }));
    await expect(verifyRetainedCapture(dir, "test")).rejects.toThrow();
  });
});
