# 📦 Change groups: facts about `repo land` (read-only research, 2026-12-23)

Base: `🧰️framework/🛍️products/🦑️repo/🔨️modules/`. Paths below are relative to `📚️library/🏗️build/` unless prefixed otherwise. Nothing was built, run or landed.

## 1. What `repo land` does as a changeset

- **Entry and verbs.** `🚉️land/⌨️command/🟦️.ts:28` accepts `checkout|delete|check|verify|apply|batch|rollback|status|baseline`. `:53` documents the exit codes: 0 landed/checked/rolled back, 1 gate failed, 2 refused, 3 queued.
- **Stage folder.** A stage is a user-chosen directory, not a fixed path under `~/.local/share/semio/`. `landCheckoutV1` (`🚉️land/🟦️.ts:152`) writes `stage.json` (`version`, `id`, `lane`, `title`, `bases` = base hash per path or `null` for new, `deletes`), `tree/<path>` (staged bytes) and `base/<sha>` (the base bytes). `landDeleteV1` (`:171`) does the same for deletions. The stage id defaults to the folder basename.
- **Changeset build.** `landChangesetV1` (`🚉️land/🟦️.ts:196`) turns the stage into entries `{path, op: write|delete, base, after, area}` plus bytes. Unchanged files drop out. Limits (path length, entry count, bytes, `..` segments) come from `🚉️land/🔣️.json`.
- **Run order.** `landRunV1` (`🚉️land/🧭️flow/🟦️.ts:67`): base check or 3-way rebase (`landSettleBasesV1`, `:40`) → claim lines (`🛎️claims/🟦️.ts:22` `landClaimHoldV1`) → health wait → overlay slot (`landAwaitOverlaySlotV1`, `:102`) → overlay build (`landRefreshedBuildV1`, `:106`) → gates on the overlay (`landRunGatesV1`, `:109`) → admission window (`landAwaitAdmissionV1`, `:135`) → area locks (`landLockV1`, `🟦️.ts:426`, alphabetical, `landing.lock.<area>` directories) → re-check of bases under lock (`:156`) → rollback point (`:158`) → atomic apply (`:160`) → read-back verify (`:162`) → `landings.md` append (`:172`) → live tests of deferred files, rollback on red (`:174`).
- **Gates and refusals.** A failed gate or refused base applies nothing. Cancel before apply applies nothing. The apply itself is never interrupted (`:66` doc comment).
- **Atomic apply.** `landApplyV1` (`🟦️.ts:322`) writes all new bytes to hidden `.land-<pid>-<i>.tmp` files first, then renames in a safe order (`landApplyOrderV1`, `:296`, topological on imports), deletes last. On failure it restores every renamed file and bumps area generations. Locks are the lock directories plus generation counters.
- **Rollback id.** `landRecordRollbackV1` (`🟦️.ts:398`) id = `<stage.id>-<UTC stamp>-<sha256 of path+after, 6 hex>`. It writes `rollback/<id>/rollback.json` and `before/<path>` under the cache directory. `repo land rollback <id>` (`:407`) refuses if a landed file changed since (`rollback.diverged`).
- **Cache directory.** `landCacheDirectoryV1` (`🟦️.ts:73`): `$SEMIO_LAND_CACHE/<hash12>` if set, else `~/Library/Caches/semio/land/<hash12>` (darwin), `%LOCALAPPDATA%` (win32), `$XDG_CACHE_HOME` or `~/.cache` (linux). The `~/.l/<4 hex>` short parent (`🪟️overlay-base`, line 5, via `checkoutShortParentV1`) holds the scratch overlays. Nothing in the land code uses `~/.local/share/semio/`; that directory exists on this machine but belongs to other stores.
- **`landings` counter.** There is no numeric counter. `LandResultV1.landings` (`🧭️flow/🟦️.ts:19`) is a boolean that is true once the apply and the `landings.md` append happened. The append is `landAppendLandingV1` (`🟦️.ts:453`): append-only, one section per changeset (`## <wave> <lane>: <title>`), with time, locks, held ms, file list (+ new, ~ changed, - deleted), gates and the rollback id. Policy: `landings.file = landings.md`, `defaultWave = "Landing"` (`🔣️.json:29`). The wave comes from `--wave`, then `SEMIO_LAND_WAVE`.
- **Batch.** `🧺️batch/🟦️.ts:123` lands an ordered list of file-disjoint changesets in one admission. It judges them as one cumulative overlay, applies each with its own rollback point and landings entry, and on failure rolls back the already-applied ones (`:239`).

## 2. How landed files reach the replica, and set marks

- Land writes the live tree directly (`landApplyV1`). The replica then sees ordinary file events. It does not get a "landing" event.
- Publication groups events into change sets. `🤝️shared-worktree/🔁️replica/🟦️.ts:3103` and `:3138` call `markSetsV1` (`🧳️change-sets/🟦️.ts:105`) when `fleetReadsSetsV1` is on. It calls `setPlanV1` (`🤝️shared-worktree/🎣️tiers/🟦️.ts:625`) over the put and delete events. Members are in path order, split at `maxBytes` = 64 MiB, and a window with more than `maxMembers` = 256 members is left unmarked as a bulk import (`🎣️tiers/🧬️schema/🔣️.json:1232-1233`). Each set is marked with the hlc of its first member.
- The receiver side is `🧳️engine-sets/🦀️.rs` (`Sets`, `verdict`, `mark`, `counts`, states `Ready|Missing|Conflict|Superseded|Foreign`, conditions `Waiting|Staging|Held`) and the twin `🧳️change-sets/🚦️gate/🟦️.ts`. A receiver applies all members or none.
- So: the landed files are published as one set only when they fall into one quiet window and at most 256 members. A landing larger than that is unmarked, and the receiver applies it per file. I did not read the receiver apply path to confirm the unmarked behaviour.

## 3. Sealed snapshots and live overlays (stable view for builds and promotions)

- Two different "sealed" things exist.
  - **Sealed implementation** (`🏛️sealed/README.md`): the build tool runs from a content-addressed snapshot of its own sources. Promotion (`🏛️sealed/🔁️promoter`, `📤️promotion`) moves the live code into the snapshot under one SQLite exclusive lock per entry. `SEMIO_REPO_SEAL=promote` promotes now and runs nothing. `promotion: explicit` keeps peers' edits out of the digest until promoted.
  - **Sealed checkout snapshot** (`📸️snapshot`, lane roots, `🧷️origin`): a snapshot of a checkout revision. Its exact use by test runs was not read in depth.
- **Live overlay of a land.** `landRefreshedBuildV1` builds `overlay` under the cache directory (`🪟️overlay/🟦️.ts`). The overlay is the live tree copy plus the changeset. Gates read only the overlay, so a live edit during the gates does not change what is judged. `landSnapshotV1` (`🔁️recheck/🟦️.ts`, called at `🧭️flow` line 108) records the input digests. A later re-check (`landDriftedV1`, `:119`) reruns only the gates whose inputs changed (`landRecheckScopeV1`, `:98`), up to `rechecks.maximum` = 3.
- **`overlay.inputs`.** `🚉️land/🔣️.json` lists the tree paths copied into the overlay (`.cargo`, `.devcontainer`, `.github`, package policy files and so on). `landCopyInputsV1` (`🚉️land/📥️inputs/🟦️.ts:6`, called at `🪟️overlay/🟦️.ts:358` and `:403`) clones folders and copies files. The comment at `📥️inputs/🟦️.ts:21` says files that a failing test reads with `ENOENT` are learned from the failure and must then be declared in `overlay.inputs`. The overlay is built before a test is chosen, so inputs are not guessed.
- **`runBoundedPromotionV1`** (`🌐️remote-execution/🚀️offload/🔬️checkout-test/🛫️flight/🪓️deadline/🟦️.ts:8`). Spawns a command in its own process group with `SEMIO_REPO_SEAL=promote`, bounded by `limitMilliseconds`, with a grace period for open pipes. Expiry or abort kills the whole tree (SIGKILL). It always settles.
- **Checkout-test worker** (`🔬️checkout-test/👷️worker/🟦️.ts:267`): calls `runBoundedPromotionV1` with `repo test-file` to promote the implementation before serving. The result is `{ready, detail}`, and the detail is bilingual on expiry.
- **Checkout-test overlay path** (`🔬️checkout-test/🟦️.ts:117-136`): a request names a `cut` (replica revision) and optional `overlay.entries` with `base` hashes. `awaitCheckoutRevisionV1` (`🔬️checkout-test/🧭️replica/🟦️.ts:202`) waits until the replica reaches the cut and the bases match. Then the overlay is built with `input.overlay(...)` and the gate runs against it. A base mismatch refuses with `input-differs`. An overlay that cannot be built refuses with `not-ready`.

## 4. `repo claim`

- Dispatcher: `🏷️claims/⌨️command/🟦️.ts:31` (`runClaimCommandV1`). Verbs: `add` (exit 1 if another agent holds a file), `release` (`--fixed` when the edit landed), `list`, `who`. Agent name from `--agent`, else the session agent, cleaned by `claimAgentNameV1` (`🏷️claims/🟦️.ts:19`).
- Ticket: `claimTicketV1` reads `SEMIO_TICKET_DIR` under `🎫️tickets/`.
- Store: `claimStoreV1` (`🏷️claims/🟦️.ts:34`) uses `SEMIO_FLEET_STORE_ROOT` and `SEMIO_FLEET_ORIGIN`, else `machine.json`. With a fleet store, claims are shared across machines. Without one, they are local under the machine state. The file-claim logic is in a module outside this search (`🔨️modules/📁️filesystem/🏷️file-claims` does not exist at that path; the import resolves elsewhere, not checked).
- Landing reads claims too: `landClaimLinesV1` and `landClaimHoldV1` (`🚉️land/🛎️claims/🟦️.ts:22`) hold the claims of the landed paths for the apply, then release with `landed` true or false.
- Replica side: `🤝️shared-worktree/🔁️replica/🏷️claims` (not read in depth).

## Open points (not verified)

- The receiver apply path for unmarked sets and the all-or-none guarantee (`🧳️engine-sets`, `🧳️change-sets/🚦️gate`) were only read by their headers.
- The `landings` file lives at `<root>/<limits.locks.root>/landings.md`, the same ticket folder as the lock root in `🔣️.json:22`. I did not confirm that the file is replicated.
- Test runs (`repo test-file`, `🔬️gates`) were not executed.
