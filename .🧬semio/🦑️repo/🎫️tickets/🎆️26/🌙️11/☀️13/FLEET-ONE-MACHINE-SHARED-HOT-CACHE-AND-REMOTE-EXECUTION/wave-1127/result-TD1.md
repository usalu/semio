ready to land: /Users/ueli/semio-wave-sp/1203/TD1/stage (queued `TD1 ... K1e,PS1,N4b`; stacks on PS1's gc file and N4b's shard file, which it contains with the TD1 edits)

# TD1 (wave 1203): three always-red test files made deterministic

## (1) entry-child.test.ts: two causes, neither the hardcoded directory alone
- Directory: it resolved `.🧬semio/.../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated` against the cwd (missing). Now it uses `SEMIO_TEST_ARTIFACT_DIR` (created recursively, bilingual error when unset) like every other fixed-scratch test.
- API drift: `withOwnedPlaygroundSourceOverlayV1` is now `(invocation,cut,phase,body(overlay,control))`; the test still passed the old six arguments (`{} as never,control,control`) and died on "Live Original resource control issuance required". Fixed, the overlay child takes the overlay's own control.
- Why the child never said hello (found by printing the channel diagnostics from a scratch overlay): the child crashed with `held.root` of `undefined` before hello. `withRootReceivedPlaygroundV1` retains a cut only for a request carrying the source-cut flag (`rootDevPlaygroundRequestV1(argv).sourceCut`); the test's argv had none, so the root router just dispatched and `rootReceivedPlaygroundV1` was undefined. argv now ends with `PlaygroundProtocol.const.sourceCutFlag` read from the birth schema (no literal).
- After: 1 pass (the full parent/child round trip with the fixture oracle).

## (2) drift test: an always-running core
- New independent oracle `🧪️tests/🐍️.py` (`os`, `hashlib`, `json` only: bytes decide a file, directory identity by lstat, listing digest by its own scandir plus UTF-8 byte sort, absences by `lexists`, required manager files).
- Two always-running tests on the fixture tree: fresh/edited drift equals the recorded `expected` AND the oracle (before and after the edits, manager scope, schema `NativeDriftRequest`), and a touch with equal bytes is no drift / a vanished file / a changed accent file are told apart by both readings. The native-reader case stays as the third test (`skipIf` no executable) and shares the scenario helper. Directory under `SEMIO_TEST_ARTIFACT_DIR`, else the system temporary directory.
- After: 2 pass, 1 skip (native), file no longer skipped-only. The `as readonly (readonly [string,"f"])[]` cast that failed the typecheck is replaced by a typed map.

## (3) gc "a split cache root is measured image by image"
- The volume measurement is a port: `measureNativeImageShardRootV1(path, measure=measureNativeImageShardFreeV1)` (shard module, stacked on N4b) and `UnitImageMeasureV1` on `measureUnitImagesV1`, `worstImageNeedBytesV1`, `gcCapacityBytesV1`, `measureVolumeV1` (gc module, stacked on PS1); defaults are the host reading, so every call site is unchanged.
- The test runs on fixture volumes (home 32 GiB, a 2 GiB shard): roomy, 4000 GiB home (the host that broke it: capacity 4002 GiB, not 1000), a full shard alone makes it needy while home does not, an unreadable image counts 0. Sums are plain arithmetic, not module output.
- Also typed the pre-existing strict matcher at the out-of-space oracle line (`expect<unknown>`), which failed the touched-file typecheck.
- After: gc test file 19 pass, 0 fail.

## Proof
Land overlay `~/.l/3f08/boot-TD1` (one boot, nice 10, deleted): `repo test-file` on the three files: 3 passed (drift 2 pass 1 skip, gc 19, entry-child 1). Stage-restricted `repo typecheck --local` on the 5 files: passed, 42 files (37 importers). Overlay held live plus the TD1 edits only: the gc and shard edits were applied by one script to the live files there, and to PS1's and N4b's versions for the stage (same replacements; PS1/N4b closures need other unlanded stages, so they were not booted). The land gate proves the stacked result after PS1 and N4b land. No `repo land check` (no hand-resolved merge).
Files: entry-child.test.ts, drift tests `🟦️.ts` + new `🐍️.py`, gc `🟦️.ts` and its test, shard `🟦️.ts` (artifacts copy; the packages re-export file needs no change).
