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
