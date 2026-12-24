# Landing queue, 23 December (kept by fleet-cache-hits)

Stage folders are in `~/.local/share/semio/` (mine in `cache-hits/`, disk session's in `disk-stage/`). Who asked is in brackets; tell them the rollback id or the refusing gate.

## Order
1. Evening group (`cache-hits/stage-evening`, `cache-hits-build-evening.sh`), in its gates.
2. Right after it: `disk-stage/snapshot-base-home` plus restoring `context.home` / `root` as 4th argument of the two `snapshotBaseV1` calls in disk-recovery (the evening stage drops them) [disk].
3. `gates-side-by-side-stage` with `stage-quickcheck-stage`, `verdict-setup-stage`, `known-reds-stage` (fleet-status reds) if no file is shared [offload]. First run with nothing heavy on the hub; record peak memory and seconds per gate.
4. Bundle A (below 256 files / 64 MiB): `agent-mesh-stage` [mesh], `held-puts-publication-stage` then `held-stage-probe-stage` when ready [recovery], `promotion-cause-stage` [offload], `missing-half-guard-stage` + `guard-status-stage` [native], `health-refused-stage` [health], `change-groups-stage` (current content; guard observes only) [change-groups], cache memory bound when typed.
5. Bundle B: lock group, alone. No stage in stock: tell native-green "locks now" (6 or 8) and it generates [native]. Its lock-group-1/2/3 and lock-refresh stages are dropped.
6. Bundle D: `remote-access-stage` (Rust twins must compile first) [remote-access], `disk-stage/fsmonitor-bound`, `disk-stage/fsmonitor-tests`, `health-record-stage` [health], `disk-stage/install-keep` [disk].
7. Bundle E: `agent-mesh-start-stage`, `agent-mesh-keyed-stage` [mesh], `journal-deaf-watcher-stage` [offload], `disk-stage/git-pack-audit` (--rebase; tell disk when live), `receive-only-finding-stage` (Rust twin uncompiled) [recovery], `remodel-testkit-stage` (needs a cargo check of the remodeling crates) [native], `scheduler-failure-causes-stage` [offload], `growth-kill-records-stage`, `growth-sidecar-path-stage`, `growth-closure-logs-stage` when its check is rerun [health], `cache-write-progress-stage` then `cache-scan-publish-stage` (same file, check the overlap) [recovery].
8. `implementation-digest-2-stage`, only once the scheduler and every reachable agent run stage 1 [offload].

## Slots between landings
- Rust compile and test only: `history-paths-port-stage` + `pack-check-resume-stage`, `replica-history-index-stage`, Rust twin of `receive-only-finding-stage` [recovery]; remote-access twins.
- One plain `tsc --noEmit` for native-green: tell it "slot now".

## Sent back
`cache-listen` (type errors in its new test), `mesh-decode` (test line 175), `stage-landdryrun` (mine: `"checked"` missing from the status union). `kept-verdicts-stage` is withdrawn.

## Rules
- Check the stages of a bundle for shared files first; if a gate refuses because of one stage, take it out and send it back.
- Rust never compiled must pass a build before it joins a bundle.
- Quick check before a slot; none on the hub while a landing runs.
- Lock files changed live tonight (root `Cargo.lock` final `1b4ed52b88` at 21:08; framework, ✏️s and hub locks at 21:00–21:02): rebase stages that carry one.

## Follow-ups after the evening group is live
- Run the 1104 affected test files (selection too wide for the gate) on the fleet, width 8, workers only; report only new reds, with the member stage.
- Ask offload whether `repo land` can start that wide run itself and file a finding on red.
- Next speed bundle: progress line between "overlay up to date" and the first gate (and whether that walk is needed); repeat only gates whose own recorded inputs changed, file by file.
- File it if a stopped landing leaves the `warm-0` lock behind (suspected, not confirmed).

## Updates after 23:00
- Evening group restarted 23:02 without `held-diagnosis` (57 files, no Rust); `held-diagnosis` joins the first bundle that has Rust, after a compile of its own. Rust and TypeScript stages never share a bundle.
- After bundle A: stop and wait for the coordinator's word.
- Slot after the evening landing: hub cargo for change-groups (`change-groups-engine-check`: test `-p semio-framework-replica-engine-sets -p semio-framework-replica-engine-follow`, then build `-p semio-framework-replica-daemon`); tell them "slot now".
- `missing-half` files are byte-identical in `change-groups-stage` and `missing-half-guard-stage`; `agent-mesh-held-stage` lands after `change-groups-stage` and `agent-mesh-stage`.
- Rust slot right after "Landed", before any other Rust: `history-paths-port-stage` + `pack-check-resume-stage`, compile and test only [recovery; tell it when free]. The change-groups cargo slot is withdrawn; `change-groups-stage` goes as it stands.
- Bundle A also: `held-stage-probe-stage`, `why-not-ready-held-stage` (both three-way if my edit moved the base) [recovery]; the capacity fallback stage that charges max(booking, resident tree) when its path arrives [health].
- `agent-mesh-held-stage` after `change-groups-stage` and agent-mesh stages 1-3 [mesh].
- Bundle D also: `disk-stage/hub-store-reclaim` with `install-keep` (--rebase if moved; no type check yet) [disk]; `remote-access-stage` + `binary-rollout-stage` together, tell remote-access when both are live.
- Root `Cargo.lock` on live: `4fc580a155` (22:58) [native].
- Last bundle (after E): `statusbar-dashboard-stage` (13 files, no Rust, quick check 0 errors); do not reinstall the status bar app, `worker-status` stays held; reply only if refused [statusbar].
- 23:32 evening group LIVE, rollback `stage-evening-20261223T223215-7a8798` (57 files). Rust slot given to recovery; next landing waits for its "done".
- Next landing ready: `cache-hits/stage-speed` (23 files: gates side by side, stage quickcheck, verdict setup, known reds; built with `cache-hits-merge-json.py`, quick check 0 errors). Command: `cache-hits-land-beside.sh`, nothing else heavy on the hub; record peak memory and seconds per gate.
- Rust slot done 23:4x: `pack-check-resume-stage` compiles, 10/10, may join the Rust bundle with held-diagnosis; `history-paths-port-stage` has 16 failing engine tests, do not land (baseline run open).
- 00:45 bundle A first run refused (nothing applied): `fleet-status` test "storage reader" cannot pass in a landing overlay on this hub (overlay symlinks `.cache/b/g/fixed.dmg`, reader rejects links), and three nested build-suite-law cases hit deadlines while suite-law and tests ran side by side. `guard-status` (also declares finding `guard-alarm` without a seeded case, hidden by a live red) and `agent-mesh` (select that test) taken out; need the overlay defect fixed first. Side-by-side figures: typecheck 207 s alone, suite-law and tests together 128 s / 804 s, lowest 10.4 GB free.

## State 24 December 01:50 (stopped after bundle A, waiting for the coordinator's word)

### Live tonight (rollback id)
- Evening group, 57 files, no Rust: `stage-evening-20261223T223215-7a8798`
- Speed (gates side by side, stage quickcheck, verdict setup, known reds): `stage-speed-20261223T231436-a432a1`
- `suite-law` never overlaps another gate (policy, 1 file): `stage-suite-law-alone-20261224T002842-1e90d1`
- Bundle A, 72 files (held puts, held-stage probe, promotion cause, missing-half guard, change groups, cache memory bound, fsmonitor bound and tests, snapshot base home): `stage-bundle-a-20261224T004819-3585e8`

### Gate times of bundle A
typecheck 79 s, suite-law 126 s, tests 655 s, 18 minutes in all. First side-by-side runs: typecheck ran alone (181-207 s), suite-law beside tests, lowest free memory 9.9 GB; suite-law failed twice on nested 2 s deadlines there.

### Sent back or held
- `agent-mesh-stage` (and stages 2, 3, held): selects the `fleet-status` tests, which cannot pass in a landing overlay on this hub.
- `guard-status-stage`: same test, and it declares finding `guard-alarm` without a seeded case (hidden because the test is already red on live).
- `health-refused`, `why-not-ready-held`, `held-diagnosis`, `pack-check-resume`: wait for a Rust bundle (Rust never mixes with TypeScript).
- `history-paths-port-stage`: 16 engine tests fail, do not land.
- `cache-listen`, `mesh-decode`, `stage-landdryrun`: type errors, not fixed.

### Open
- Defect to fix first: the landing overlay links `.cache/b/g/fixed.dmg` as a symlink and the storage reader refuses links, so no stage that selects the `fleet-status` tests can land from this hub.
- Flaky reruns under side by side are not run alone.
- Run the 1104 affected test files of the evening landing on the fleet (not done).
- Queue not started: bundles B, D, E and the status bar stage, as listed above.

- 24 Dec 03:20: change guard budget landed alone on coordinator order: `change-guard-budget-stage-20261224T022041-0b7382` [change-groups]. Effect on g1-m21 not measured.
- 24 Dec 04:25: held-stage cargo probe fix landed alone: `probe-nodeps-stage-20261224T032518-0a06c1` [worker-recovery].
- 24 Dec 04:55: storage reader test landed: `storage-reader-stage-20261224T035546-65ad68`.
- 24 Dec 05:47: agent mesh + mesh notice (19 files, `cache-hits/stage-agent-mesh`) landed: `stage-agent-mesh-20261224T044746-973aaa`. `guard-status` left out: no test case for its `guard-alarm` finding. `agent-mesh-keyed/start/held` must not land [agent-mesh].
