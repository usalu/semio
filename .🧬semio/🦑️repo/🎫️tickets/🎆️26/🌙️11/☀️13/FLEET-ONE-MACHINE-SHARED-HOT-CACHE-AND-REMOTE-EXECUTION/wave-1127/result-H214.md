READY: SP/H214/s1 (the H171/stage-1 content as a valid stage; bases = live; typecheck passed 11/29 05:39 on the coordinator within the cumulative window of all five stages, and alone earlier on worker g1-m15 (53 s); interface tests 33/0 on g1-m07, cutoff test 5/0 on g1-m15; lands alone, any time)
READY: SP/H192/stage-2 (bases = live, 0 stale; both modules it needs are live (`🌊️backlog` readBacklogFactsV1, `watch-policy`); typecheck passed 05:39 (cumulative window, coordinator); doctor main 17/0, probes 27/0, fleet-status 37/0 on workers g1-m07/g1-m03; it now also carries the doctor probe test repairs, so land it BEFORE or without conflict against H144/stage-2, which no longer touches that file)
READY: SP/H144/stage-1 (rebased: pool product file merged three-way onto live, 0 conflicts, bases = live; typecheck passed 05:39 (cumulative, coordinator); registry-transient 2/0 run locally; REDUCED from 9 to 7 files, see below; land before SP/H203/s6, which waits for its TS1294 fixes)
READY: SP/H144/stage-2 (15 files, bases = live; typecheck passed 05:39 (cumulative, coordinator); single-service test fixed and passing 1/0 locally in a C-locale process; the other 14 files as proven by H144 on workers, not re-run)
READY: SP/H148/stage-1 (2 files left, bases = live; typecheck passed 05:39 (cumulative, coordinator); native-build capture test 85/0 run locally; receipt test NOT proven here, see below; independent of H203/s2: order irrelevant)
(SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad)

# H214: repair of four refused stages (11/29 05:00-05:45)
Typecheck of all five stages cumulatively: real land typecheck test via T/🧰️scripts/H214/tc-local.sh (budget-table mutex held, live file-budgets table restored byte-identical: `budget-restored-identical`), ran on the coordinator, one process, 107 s, load 15-22, because three worker windows for H192/stage-2 ended in 'no-idle-machine'/'queue-timeout'. Nothing else ran on the coordinator except single test files marked below.

## 1. H171/stage-1 -> SP/H214/s1
The bare tree had no stage.json. Rebuilt with `repo land checkout` (bases recorded from live, which was byte-unchanged since H171 staged: mtime 11/26), the five staged files copied into the tree, title 97 chars, lane H214. Importers of the interface module (unit-cache 📜️script.ts, build inputs, cutoff test) were checked: stage-1 only widens `settleUnitInterfaceV1` with an optional `exports`; policy namespace v2 resets check-unit identities once (intended).
Fix beyond the owner's tree: test 'the policy is a closed constant of the schema' listed the old six policy keys (fails 32/1 with the new `canary` and `exports` keys); now eight keys. After the fix 33/0.
Not covered: stage-2 (key wiring) untouched and still held.

## 2. H192/stage-2
Reds at 02:02 were: dangling imports (both modules are live now) and the backlog test (passes now, fleet-status 37/0). The two doctor probe reds are NOT caused by the stage and are repaired in it (they fail on live):
- 'capacity: grants ...': a grant row without its `<id>.format` sidecar is read as a foreign row (observedMegabytes null). The test now writes the sidecar with `Protocol.grantFormat` from the host-capacity schema.
- 'storage: the shard images ... grow': the shard lifecycle port is `create/resize/retire` (was `grow`); the fake lifecycle follows. Also the real-hdiutil grow test skips when the temp volume lacks the dependency need + 10 GiB (the same repair H144/stage-2 carried; moved here, removed from H144/stage-2 so the two stages are file-disjoint).
After: doctor probes 27/0 (incl. replica probe test), main 17/0, fleet-status 37/0 (Python oracle cases included).

## 3. H144
- stage-1: pool product base rebased (three-way, clean). The two red tests of the 02:51 land check:
  - sdk-foundation-admission: the failure is the land overlay (its `✏️s/🔌️plugins` is a symlink, and the Bun membership reader refuses linked source dirs by law). I added a real-membership root (realpath of the plugins dir), which moved the failure on to `Dependency policy authority must not follow a link: CLAUDE.md` = the loader fix that sits in H144/stage-3 (root CLAUDE.md is a symlink to AGENTS.md). H205/stage does NOT carry that loader fix (it holds suites/land files only). So the test is dropped from stage-1 (stays as live, red) and needs H144/stage-3's loader file(s) (`🕸️dependencies/🧭️direction/🏗️construction`) landed; I left stage-3 untouched as told.
  - executable-owners: dropped from stage-1 (stays as live). With a private repository workspace the Go build now runs (the workspace has no adopted Go toolchain: it downloaded the pinned go 1.26.9, 64 MB, on the worker) and then fails to compile (`undefined: EntityKindCatalog` in the client package on worker g1-m07: probably the worker replica lacks the generated `🏷️entity-kinds/🐹️.go`; not confirmed). Needs a Go-toolchain adoption in `🧫️private-repository/🧰️adoption` (like Rust/Nx): a design task, not a repair here.
- stage-2 `single-service`: NOT load-sensitive and not a real product red. Cause: the test greps `ps -eo args` for the service row by its emoji file name `🖥️service-main.mjs`; outside a UTF-8 locale `ps` escapes every non-ASCII byte (`M-p...`), so the row never matches (reproduced on the coordinator with an empty LANG: same failure 'Received length: 0', passes on a worker with UTF-8). Fix: match on the ASCII part `service-main.mjs` (+ implementation + load log path). Now 1/0 in the C locale. No declared need required.
- H144/stage-2 also lost the doctor probe test file (moved to H192/stage-2, see above).

## 4. H148/stage-1
The warden fixture row was already identical to live (someone landed the same content): removed from the stage, so the stage no longer touches `host-capacity/...` at all and has no ordering relation to H203/s2 (s2 edits host-capacity decision/tests/lent-backfill). Remaining: native-build capture test (85/0 locally) and fixed receipt test. The receipt test could not be run through a proof copy: the `plain` suite harness fails at 0.9 s with `owned-capture-encoding` (invalid UTF-8 on the child's stderr) on worker and locally, for the live-path run in its own suite (native-storage) the LIVE version fails 1 (stale) as H148 reported; H148 proved the staged fix 2/0 with its own overlay. Not proven here.

## What never ran
`repo land check` / any land gate; the staged product files of H144/stage-1 (fleet-rehearsal, parser-projection, images, pool) beyond the typecheck; the 14 unchanged H144/stage-2 files; receipt test (above); real-Cargo unit-cache tests; Linux/Windows.
Scripts: T/🧰️scripts/H214 (tc.sh, tc-local.sh, make-proof.py, make-mirror.py, prove-list.sh); proof folders removed.
