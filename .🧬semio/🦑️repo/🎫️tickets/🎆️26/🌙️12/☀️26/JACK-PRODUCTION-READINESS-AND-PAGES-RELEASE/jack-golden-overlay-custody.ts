import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { stageOverlayLockV1, stageOverlayPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";

type Row = { path: string; sha256: string };
export type GoldenSource = { root: string; packageId: string; metadataSha256: string; sourceDigest: string };
const generated = join(import.meta.dirname, "🗑️generated");
const input = join(generated, "jack-golden");
const manifest = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/📦️packages/🦀️rust/Cargo.toml";
export const oracle = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/public-oracle.mjs";
export const oracleSha256 = "a127ae5c8653fa20c054d31f7d202cba12d2d020fb79739510497669199e7f5e";
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

/** 🔏️ Proves the sealed Jack source before and after using its physical overlay. */
export async function withGoldenOverlay<T>(
  pins: readonly (readonly [string, string])[], nestedLock: string,
  run: (held: GoldenSource) => Promise<T>,
) {
  const [seal, probe, stage] = await Promise.all([
    Bun.file(join(generated, "jack-golden-overlay-seal.json")).json(),
    Bun.file(join(generated, "jack-golden-overlay-probe.json")).json(),
    Bun.file(join(input, "stage.json")).json(),
  ]);
  assert.equal(stage.id, "jack-golden");
  assert.equal(seal.overlay, probe.overlay);
  const root = stageOverlayPathV1(dirname(probe.overlay), input, stage.lane);
  assert.equal(root, seal.overlay);
  assert.equal(seal.lock, nestedLock);
  assert.equal(probe.lock, nestedLock);
  assert.equal(seal.sourceRowsSha256, probe.sourceRowsSha256);
  assert.equal(seal.metadataSha256, probe.metadataSha256);
  assert.equal(seal.manifest, join(root, manifest));
  assert.equal(seal.target, "semio_s_artifact_trinity_jack");
  assert.match(seal.packageId, /#(?:semio-s-artifact-trinity-jack@)?0\.1\.0$/u);
  const rows = seal.rows as Row[];
  assert.equal(rows.length, 1931);
  assert.equal(new Set(rows.map(row => row.path)).size, rows.length);
  assert.equal(hash(JSON.stringify(rows)), seal.sourceRowsSha256);
  const checks = new Map(rows.map(({ path, sha256 }) => [path, sha256]));
  assert.ok(!checks.has(oracle) || checks.get(oracle) === oracleSha256);
  checks.set(oracle, oracleSha256);
  for (const [path, sha256] of pins) {
    assert.ok(!checks.has(path) || checks.get(path) === sha256, path);
    checks.set(path, sha256);
  }
  async function prove() {
    assert.equal(await realpath(root), root);
    for (const [path, sha256] of checks) {
      assert.match(sha256, /^[0-9a-f]{64}$/u);
      assert.ok(path.split("/").every(part => part && part !== "." && part !== ".." && !/[\\:]/u.test(part)), path);
      const absolute = join(root, path);
      assert.ok((await realpath(absolute)).startsWith(root + sep), path);
      assert.equal(hash(await readFile(absolute)), sha256, path);
    }
  }
  const release = stageOverlayLockV1(root);
  try {
    await prove();
    const result = await run({ root, packageId: seal.packageId, metadataSha256: seal.metadataSha256,
      sourceDigest: seal.sourceRowsSha256 });
    await prove();
    return result;
  } finally {
    release();
  }
}
