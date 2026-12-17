# Guarded Stage Composition Primitive — December 12

The isolated `.cache/guard-cut` stage adds a schema-validated held read view over a genuine issued playground source cut. The owner reads the real Land changeset, verifies the held snapshot and source identity, compares every staged base to both snapshot rows and current live files, rejects disallowed paths and symlinks, retains staged write bytes, and rechecks stage identity, stage digest, live bases and held snapshot before returning. The view returns independent byte copies and expires at scope exit. Snapshot verification exposes progress, and reads accept the held cancellation signal. It changes no live source and no CLI route.

This is a byte composition view, not a fully materialized or sealed checkout. Its stage digest binds path, operation, base and after hashes; it does not attest staged mode, a full link inventory, a candidate checkout receipt, generated prerequisites, Cargo preparation, browser completion, or an activation destination. The read-only base may intentionally predate unrelated live changes; only staged bases are checked against live. A journal or generation proof is still required if a future caller claims all unmodified live bytes are current, including detecting ABA edits. Do not treat this plan as permission to publish or as a source-cut receipt. The generic checkout snapshot owner still needs the schema-first composition and seal seam described in guarded-stage-browser-seam-dec12.md.

The staged schema and fixture cover changed, added, deleted, unchanged files. The real integration fixture uses an issued source cut and original control, independent Noble SHA-256 and Ajv validation. It verifies added and changed content, deleted refusal, unchanged content, cloned-plan refusal, scope revocation, stable captured bytes across a temporary stage edit, rejection when stage drift persists, rejection when live base differs, and rejection when the stage base matches new live bytes but not the held cut. The final test also checks progress. It does not yet test every symlink, cancellation race, platform or receipt boundary described in the seam design.

First red (`20261212T061329383Z-26374-fjtub3`) was the deliberately missing module. Final `repo stage test` (`20261212T062342159Z-38825-7x5jk5`) passed 1 test / 17 assertions. Final `repo stage typecheck` (`20261212T062417438Z-39466-vg60f3`) passed the two named files; it reported 30 unrelated errors outside the counted scope. No native build or browser publication was run.

Stage manifest SHA-256: `9992e943171ea67942980768182f2a81a3a37a8fd798ffd001fa1c7237e1a1fb`. Its only checked-out pre-existing cut module has base and current live SHA-256 `f1918f207907a1909c88b760a8424779352d359b86c9fc459008db6ec0793482`; its staged bytes are unchanged and therefore omitted from the changeset. The five new staged files, relative to `🎛️commands/🛠️dev/📸️cut/🧩️guarded-stage`, are:

- `🟦️.ts`: `c4497292283e099a9b30f475ce15bb19b6f8924097b503f222d565ff2f3dfdb0`
- `🧬️schema/📋️plan.json`: `e5c1dd1052d7cfc94ceb75acee556352ca79fef1e9c8eb4a8d88b6c1081bde6a`
- `🧬️schema/🔣️.json`: `bb787ddd2bc2911c4a3c05bbb02ebbea13e8ffd7544bbd925092b694047a5974`
- `🧪️tests/🔣️.json`: `b1df0c37ffc20c04a294efc6885125da75926b8eb945474e37777b9e290b5fbf`
- `🧪️tests/🟦️.test.ts`: `3d69140545b090eaf600b37a05f751d39862b97942878cdfeddff72bb9e696e4`
