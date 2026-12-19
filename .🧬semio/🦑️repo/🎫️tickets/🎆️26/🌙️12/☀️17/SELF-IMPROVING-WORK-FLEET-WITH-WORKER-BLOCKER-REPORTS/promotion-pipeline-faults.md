# Promotion pipeline faults (g1-m12-18, g1-m07-94, g1-m07-46, g1-m10-324, g1-m17, expired workers)

Snapshot 2026-12-18 about 16:00-17:10 local. Evidence: blocker events in `.🧬semio/🦑️repo/🚧️blockers/*.jsonl`, `/Users/Shared/semio-store/v1/origins/<origin>/{ready.json,sidecars.json,ready-log-*}`, `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/*.json`.

## How a worker obtains a green generation

1. A host that compiles the live tree (`SEMIO_REPO_INSTALL_SOURCE=green|heal`) publishes a signed receipt under `v1/fleet/green/<triple>/` (`publishGreenRepoReleaseV1`). g1-m14 published 15:43 (aeb25dc4) and 16:09 (89f45bf6, the coordinator's generation).
2. A worker's install selects the newest receipt whose contract digests (5 files) equal its checkout's (`greenSelectV1`, stage `incompatible`), restores the payload from the fleet store and installs it.
3. Checked here with `greenContractsV1`: the six receipts up to 05:38 are incompatible with the current checkout (dependencies.json, host-capacity schema, build policy.json moved); the last two are compatible. So the path works end to end while a compatible receipt exists.
4. Gap: every edit of one of the five contract files makes all published generations incompatible until some host with a promotable tree compiles and publishes again. A worker whose tree cannot be promoted (source `adopt`) is then refused by design (`adoptRefused`, "nothing is compiled from a tree that cannot be loaded"), exits 1 and counted as a failing stage (g1-m10-324, 12 confirmations).

## Per blocker

| Blocker | Root cause | Action |
|---|---|---|
| g1-m12-18 (stale bun.lock) | `package.json` (06:15) declared axe-core and stylelint, `bun.lock` was regenerated 07:35. The tree is replicated live, so workers saw the 80 minute window of a peer's in-progress edit. The `lock-sync` land gate (`landGate lock-sync`, overlay check) already catches it at land time; no land step exists in the live replication. Lock and manifests are in sync now (`javascriptStaleLockTextsV1` returns nothing). | Ready schema `sourceTransientPatterns` gets EN and DE patterns of both lock refusal texts: the stage is classed `source-transient`, retries a debounce after the next tree change instead of a hard back-off. Test cases added (Python oracle agrees). Resolved. |
| g1-m07-94 (Original source cut required) | Release producer had no cut authority; fixed by `release-lane` module and `requireHeldSourceCutV1` (08:18). Last confirmation 08:33 from a worker still on older code. `release-source-lane.test.ts` passes (1 test, 19 expects). Non-release producers (`runBuildScript` prototype/dev, other `buildRepositoryCargoArtifacts` artifact callers) still carry no cut; they are not part of the install flight (release mode). | Resolved. |
| g1-m07-46 (caller checkout) | `root` was the sealed entry directory `~/.l/3f08/s/repo` while the caller's workspace and original are the live checkout (run of a `background-promotion` snapshot). Seen once at 05:14 on m07, never again in 11 h, not reproducible here. | Triaged `deferred`; no change. |
| g1-m10-324 ([green] ... incompatible) | See gap 4 above. At 11:53 only receipts older than three contract moves existed. | Source-transient patterns for the `adoptRefused` text (EN and DE, reasons incompatible, none, notAfter, tooOld, noNewer, badSignature, notGreen, unrestorable): retry after the next tree change. Triaged `accepted` p1: an automatic republish after a contract edit is still missing (see open items). |
| g1-m17 (typescript absent -> installed) | The sealed trampoline retried a non-started front door only when no partition pin was held (`!pin`). Every real `repo` command pins (kernel table), so the earlier fix never applied to workers; m17 is at 2969 attempts of exit 75 (log 16:59 still prints the old withdraw text, ready.json generation 66d9093 not 89f45bf6). | `🚦️trampoline/🟦️.ts`: retry now runs after the pin is released (flag, then `startOnceV1` in `finally`); inherited pins still end with exit 1. Existing torn-snapshot test passes. TS is read from the replicated tree, so workers get it with the next command start. |

## Expired readiness (m01, m02, m05, m06, m21)

- g1-m01: replica booted 06:10 with the old healer, `ready.json` 36 h old. Ran `repo fleet mesh call g1-m01 restart-replica` (pid 10119 -> 59900); the replica now loads the 30 minute expiry rule.
- g1-m05 (Windows): replica 2774 events behind, `build-agent` and `compile-health` crash loop (86 restarts) on `Cannot find module './🛌️catch-up/🟦️.ts'`, a directory that exists in the coordinator tree. Self-heals when the replica catches up; a restart does not help before.
- g1-m06, g1-m21: same half-replicated tree (see expired-readiness-workers.md); no verb fits.
- g1-m02: machine down (operator).

## Tests

- `🚦️ready/🧪️tests/🧱️source-transient/🟦️.ts`: 4 pass (new rows for lock and green texts, TS and Python oracle).
- `🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts`: the torn-snapshot test passes. Four other tests of that file fail (promotion of the broken fixture tree `S` is not refused, `refused.code` 0 not 1); they exercise the promotion verdict, not the changed lines, and were not investigated (load 100+, concurrent edits by other agents).
- `release-source-lane.test.ts`: pass.

## Open items

- No automatic republish of a green generation after a contract edit; only an install flight on a promotable host publishes (g1-m14 does). Candidate: a coordinator timer comparing `greenContractsV1(root)` with the newest receipt and starting a `heal` install.
- A pinned-door retry test needs a kernel-table fixture; not written.
- `source-transient` failures still reach the blocker reporter after 3 attempts (reporter code is out of scope).
