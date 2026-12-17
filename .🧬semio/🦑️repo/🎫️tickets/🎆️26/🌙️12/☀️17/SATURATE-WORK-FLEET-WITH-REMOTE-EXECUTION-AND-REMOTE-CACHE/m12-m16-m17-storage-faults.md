# m12 / m16 / m17 storage faults

## m12: `Node.js provisioning failed` (stage dependencies 3/5, 0 s run)

Root cause (inferred, the stage output of the worker is not readable from the coordinator): the failure is instant, so no download ran. `ensure_node` needs `mktemp -d` for the pinned archive; after the collector retired the images, `TMPDIR` of the worker pointed into a retired volume, so every `mktemp` (downloads, unpacks, probes) failed. The node tool store itself lives in `~/.local/share/semio/node`, outside any image.

Fix: `repair_temporary_directory` in the native bootstrap (`🔩️native/🥾️bootstrap/🐚️.sh`) drops a `TMPDIR` that is not a writable directory so the system default takes over (one place for all 8 `mktemp` users). Test `🧪️tests/🩹️temporary-directory/🟦️.ts` (missing, usable, unset).

## m17 (`lstat .cache/b/o/image.json`) and m16 (`/size is required`, `/format is not allowed`)

One shared root cause: a build image folder with a backing but no usable receipt. m17: `o` has `fixed.dmg`/`fixed.dir` and no `image.json`; the strict opener (`fixed/🟦️.ts`, existing-backing branch) reads the receipt unconditionally. m16: `r` has a receipt from an older format (no `size`, still has `format`), so the exact-publication check refuses it forever.

Rule (new, in the mesh collector): an image is a cache. A folder with a backing and no receipt, or a receipt that is not JSON, has no positive integer `size` or still carries `format`, is unrecoverable and is removed whole, so the first opener births it again (the existing never-born path). Kept: `birth-*`, repository-owned `l`/`p`, mounted volumes, anything touched within `imageQuietMilliseconds` (15 min, a publication may be in flight), every folder with a readable receipt. Rebuilding a receipt from a backing was rejected: the receipt carries identity (`dev`, `ino`, boot session, ancestry) that cannot be proven afterwards.

Code: `meshRemoveUnrecoverableImagesV1` in the mesh sidecar `🟨️.mjs`, run by `heal()` at the start and end of every `collect` before the remnant removal; policy `imageBackingNames`; notice `mesh.image-unrecoverable-removed` (en, de); `meshGateVersionV1` 27 to 28. Test in `🧪️tests/🟦️.ts` with fixture `🧫️fixtures/unrecoverable-images.json` (10 rows). Mesh suite 51 pass.

Not changed: the strict opener in `native-build/💾️storage/🧱️fixed/🟦️.ts` still throws a raw ENOENT for a receiptless backing; the collector now removes the state before the opener meets it. A reader-side verdict change (`Anchor Without Receipt Is Left To The Strict Opener`) was deliberately not made: an anchor without receipt can be a live publication of another process.

Shared with m14/m15: the m14/m18 backing mismatch and m15 `repo:install` are not touched. m14 `Ambiguous Native storage backing` may be the same family (a folder with two backings or an invalid state); this collector rule does not cover two backings.

## Delivery

Final code: gate version 29 (program and the schema copy `gateVersion`, a test now ties them: a schema naming another version makes `adopt` refuse the gate refresh, which silently kept the old gate on the workers for two rounds). The quiet check looks only at the backing and the receipt, never at `usage`/`v`, which every retry of a failing command touches.

Sealed snapshot 70a0694dc1ece274a060614a36bc57a31237feba89e873e29d9e497ba81d4ee7 (a seal needs about 20 quiet minutes after the last edit; the MCP `fleet_mesh` passes `--json --` before the digest, so use the CLI `repo fleet mesh call <origin> adopt <digest>`). adopt, collect and restart-replica done on m12, m16, m17.

| worker | result |
|---|---|
| g1-m17 | gate refreshed to 29; collect log: `o` `unrecoverable-removed`. Its readiness record is 2.5 h old: the service is in a boot loop (`the image opener found no runtime that could attach the cache images`, opener stopped after 180 s, shell lacks file access consent for the images folder). Not a storage fault; needs an operator look at that machine (consent / launcher). |
| g1-m16 | past the receipt error for a while (stage moved to promotion, now dependencies 3/5 working with a fresh record, 4 ok runs); `r` was reborn with a bad receipt once by the older code still running there; the rule removes it after 15 quiet minutes. The text of why-not-ready still shows the last error until the stage finishes. |
| g1-m12 | TMPDIR repair travels by replication of the worktree (bootstrap script is not in the sealed closure). Stage moved from dependencies 3/5 to native 1/5; the printed Node.js text is the last error of the previous stage run. |

Open: verify m16 `r` after the 15 quiet minutes and m12 once its native stage reports; m17 boot loop.
