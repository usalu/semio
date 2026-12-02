# Repo reset-intent regression (2026-11-30)

## Symptom

`repo cargo ...` failed right after capacity admission in `build:implementation-source` with
`Internal error: Bounded physical current reset intent required (reference 47101125)`.

## Root cause

Not a stale on-disk file and not a schema bug in the intent or receipt validation.

- The message is thrown only by `readInactivePublicationDataV1` in
  `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts`,
  when the entry it finds (`.reset.json`, else `image.json`) is not one physical regular file
  (`kind`, `nlink`, `dev`, `size` bound).
- Every `repo` command runs against a frozen source snapshot. The snapshot receives `.cache` as a
  depth-3 mirror (`landMirrorDirectoriesV1`, `🚉️land/🔣️.json` `mirrors: {".cache": 3}`), so in the
  snapshot `.cache/b/<partition>/image.json` is a symbolic link into the live cache.
- Since the owned-workspace law accepts a frozen snapshot of the original workspace (09:23), the
  reader accepted the snapshot as `workspace` but still derived the partition directory from it and
  observed the mirror. The nofollow namespace reports the receipt there as `kind: "link"`
  (probe: live `file`, mirror `link`), which trips the physical bound for every partition that has
  an `image.json`.
- Disk audit of all nine partitions under `.cache/b/*`: no `.reset.json` exists, every `image.json`
  is one regular file with `nlink` 1, on the volume of its partition directory, 301 to 314 bytes
  (limit 4096). Nothing stale is on disk, so no recovery or retirement of an old intent is needed
  and no cache partition was touched.

## Fix

The other session working on the module (10:54 and 10:59 today) made `ownedWorkspaceOfV1` return
the original workspace for a vouched frozen snapshot, and `readInactivePublicationDataV1` and the
reset entry point derive every cache path from that original, never from the mirror
(`requireOwnedWorkspaceV1` now returns the owned original). I kept that intent unchanged, verified
it, and added the missing tests.

## Tests

`⚡️recovery/🧪️tests/🟦️.ts` and `⚡️recovery/🧪️tests/🔣️.json` (corpus key `frozen`, language-agnostic):

- `a frozen snapshot that only mirrors the cache as links is observed through the original, never through the mirror`:
  builds a live root plus a snapshot with the real `landMirrorDirectoriesV1(.., 3)` mirror, asserts the
  mirrored receipt is a symlink (the regression premise), then observes through the snapshot with the
  environment receipt: a current receipt yields none, an obsolete receipt yields
  `unsupported-receipt-shape` bound to the live partition directory, and the budget lookup always
  receives the original root. A snapshot the environment does not vouch for is refused.
- `actualPreflightV1` now expects the budget lookup to receive the owned original
  (`ownedWorkspaceOfV1`), because tests themselves run inside a snapshot.
- `🧪️tests/🟦️.ts` of the reset module: the workspace-law test now evaluates the real
  `requireOwnedWorkspaceV1` closure (`loadProductFunctionsV1`), and the three `process` ports carry
  `env`, since the law reads `process.env`.
- Probe `probe-reset-intent.ts` in this folder shows the nofollow entry of the receipt: `file` in
  the live cache, `link` in the mirror.

## Verification

- `repo test-file` reset suite (`♻️reset/🧪️tests/🟦️.ts`): 14 pass, 0 fail.
- `repo test-file` recovery suite (`♻️reset/⚡️recovery/🧪️tests/🟦️.ts`): 7 pass, 0 fail.
- `repo capacity run --memory=1500 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --offline --locked -p semio-framework-value`
  passed `build:implementation-source` and `cargo:build-entry` source admission and was compiling
  crates (`cargo:check`) after more than 1400 s on the heavily loaded host.
