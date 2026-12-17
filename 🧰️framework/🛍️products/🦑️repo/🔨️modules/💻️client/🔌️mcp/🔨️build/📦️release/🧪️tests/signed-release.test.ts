import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { signedReleaseBinaryV1 } from "../🔏️signed/🟦️.ts";
import schema from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const digest = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

test("signing verifies the original bytes and receipts the published executable", async () => {
 const platform = process.platform as keyof typeof fixture.nativeBinaries;
 const row = fixture.nativeBinaries[platform];
 const sourceBytes = gunzipSync(Buffer.from(row.gzipBase64, "base64"));
 const directory = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "repo-release-signing-"));
 try {
  const name = platform === "win32" ? "repo.exe" : "repo";
  const source = join(directory, "observed-" + name);
  await writeFile(source, sourceBytes, { mode: 0o755 });
  const sha256 = row.sha256;
  expect(digest(sourceBytes)).toBe(sha256);
  const facts = { version: 1 as const, source: sha256, lock: sha256, configuration: sha256, toolchain: sha256, toolchainIdentity: sha256, recipe: sha256, plan: sha256, observation: sha256, binary: { name, bytes: row.bytes, sha256 } };
  const opts = { check: () => {} };
  const refused = { ...facts, binary: { ...facts.binary, sha256: "0".repeat(64) } };
  await expect(signedReleaseBinaryV1(source, refused, directory, opts)).rejects.toThrow("differ from verified compiler observation");
  const signed = await signedReleaseBinaryV1(source, facts, directory, opts);
  const observed = await readFile(signed.source);
  expect(await readFile(source)).toEqual(sourceBytes);
  expect(signed.facts).toEqual({ ...facts, binary: { name, bytes: observed.length, sha256: digest(observed) } });
  if (platform === "darwin") {
   expect(signed.source).not.toBe(source);
   const detail = Bun.spawnSync(["/usr/bin/codesign", "--display", "--verbose=2", signed.source]);
   expect(detail.exitCode).toBe(0);
   expect(detail.stderr.toString()).toContain("Identifier=" + schema.definitions.Policy.const.identifier);
   const verify = Bun.spawnSync(["/usr/bin/codesign", "--verify", "--strict", signed.source]);
   expect(verify.exitCode, verify.stderr.toString()).toBe(0);
  } else expect(signed).toEqual({ source, facts });
 } finally { await rm(directory, { recursive: true, force: true }); }
});
