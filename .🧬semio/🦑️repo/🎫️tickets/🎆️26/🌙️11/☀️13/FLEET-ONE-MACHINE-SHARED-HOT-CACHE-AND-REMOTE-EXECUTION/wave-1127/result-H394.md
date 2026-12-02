ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H394/stage (STAGED, check pending: land check not run, per coordinator rule 15:40)

# H394 dry-run and startup profile

All timings on the coordinator at load 52-72 (not a quiet machine), single runs.

## Where the time went

| Command | Before | Cause |
|---|---|---|
| `repo test-file --dry-run` | 376 s (H381: 406 s) | 1) source snapshot capture (`snapshotDueV1` treats a dry run like a real run; first run also tried to build the persistent base, ENOSPC on the cas volume) 2) `readTestFileVitestOwnersV1` natively imports every declared Vitest config; the CAD config alone imports the whole vite/ui-react toolchain: 100-113 s |
| `repo typecheck --dry-run` | 366 s (H381) | snapshot capture only; with the snapshot off it is 6-8 s |
| `repo test-file` (real, snapshot off, 1 small file) | 189 s total (34 s test) | same 100 s Vitest config loading before the run starts |

Phase evidence: `SEMIO_REPO_PROFILE=1` shows 104.9 s of 105.2 s uncovered (inside the command, after `door.light-load`); a timed script isolates `readTestFileVitestOwnersV1` = 99.9 s (resolve 0.0, policy 0.0, tables 0.0, route 0.0); a per-config timing gives CAD config 113.5 s, others 0.0-0.9 s. For typecheck, a bun cpu-profile of `runTypecheckCliV1 --dry-run` (4.6 s) shows `readdirSync`+`statSync` of the importer index scan (`typecheckImportersV1` walks all scan roots every call) as 4.2 s.

## Fixes (stage)

1. `snapshotDueV1`: a command carrying `--dry-run` is outside the snapshot policy (it executes nothing, so there is nothing to freeze); no capture, no base build, no capacity. Test: 4 operations incl. `cargo -- publish --dry-run` under mode `on`.
2. New `cachedTestFileVitestLoadV1` (test-file/vitest/selection-cache), the default loader of `readTestFileVitestOwnersV1`: a config's selection (root, include, exclude, environment) is stored under `.cache/vitest-selection/<key>.json` (machinePathV1), key = sha256 of the config, every checkout file it imports transitively (import statements), the lock file and `SEMIO_TEST_LEVEL`. Changed config or import voids the entry; a failed load is never stored; a closure over 4000 files is never cached; unreadable cache = no cache. Tests with fakes (call counts) in `selection-cache/🧪️tests`.

## After (measured with the stage code on the same machine)

| Step | Before | After |
|---|---|---|
| owners of one file, CAD config cold | 99.9 s | 63.6 s first load (one time, then cached) |
| owners, all configs warm | 99.9 s | 0.4 s (whole script 0.8 s) |
| config key (CAD closure) | n/a | 71 ms cold, 6 ms warm |
| CAD config load via cache | 67.7 s | 0.08 s (2nd call) |
| `typecheck --dry-run` | 366 s | 6.0 s measured with snapshot off (what the stage does); 4.6 s of it is the importer-index tree walk (see open items) |
| `test-file --dry-run` | 376 s | ~snapshot 0 + owners 0.4 s + 0.4 s boot = about 1-2 s warm (composed from measured parts, not one end-to-end run: the stage is not landed) |
| real `test-file`, startup before run | ~150 s of 189 s | ~1-2 s warm; the first run after a config change pays the config load once |

## Open items

- `typecheckImportersV1` still stats/reads the whole scan roots per call (4.6 s under load 52). A change-journal delta (as the snapshot incremental changelog) would remove it; not done here. A quiet machine should be well under 5 s, not verified.
- Real non-dry snapshot capture overhead was not measured: the persistent base could not be built (cas volume ENOSPC at the time), so those runs fall back to the live tree.
- `repo land proof` is not landed yet; the new tests ran on a hand-copied overlay (copy, no links), 2 pass / 0 fail.
