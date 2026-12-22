# Install window preparation (window clone, nothing live)

## Step 1: fresh guarded clone
- Clone: `window/clone`, from all source top-level entries of the live tree (59 + node_modules + CLAUDE.md). Generated and machine-local entries are left out (.git, .cache, .claude, .codex, .🧬semio, bazel-out, dist, test-results, tmp, temp, undefined, holder, staged, 🗑️generated, logs).
- The old clone (`next-install/clone`) lacked 🌎️hub, 🎓️teaching, 🏢️semio-tech, 👴️leutwiler and root files; the sibling's batches and the lock step touch 🌎️hub.
- First attempt refused: 369 links into the live tree left, `node_modules/@semio-tech/*` workspace links in read-only folders. Two fixes in `make-clone.sh`:
  - a link into the live tree whose target path exists in the clone now points at the clone's own copy (before: a copy of the live target, so package-name imports in clone tests ran live code instead of our edits); otherwise the target is copied; read-only parent folders are opened for the change and closed again;
  - a linked top-level entry (node_modules, CLAUDE.md) is copied as its target.
- Also added: `--run <clone> <cmd>` pins CARGO_TARGET_DIR and CARGO_BUILD_BUILD_DIR inside the clone (g1-server-1210) and refuses an unsealed clone; `--verify` refuses a `.cache` link and a cargo target-dir/build-dir outside the clone.
- Test `next-install/tests/make-clone.test.sh`: 11/11.

## Step 2b: our set (from the item tables, not build-our-manifest.py)
- `build-our-manifest.py` is not used (it would take any stale clone file as ours, e.g. ⚙️operations/🔣️catalog.json).
- Our set = the files the item tables list (`table-set.py` → `table-set.json`: items16.md, item2.md, items345.md, item7-lockfiles.md, item8/changed.md, item8-fixtures.md; 230 paths, 0 unresolved). Cross-check: the files written in next-install/clone after it was made (09:47:45) are exactly the same set (228 = 227 + item 2's README under 🤝️shared-worktree), apart from the two Cargo.lock files, which come from the lock step.
- New bytes: from next-install/clone. In 7 rows the table's new sha is older than the clone (later edits by another item, the merged entry schema); the clone bytes are taken.
- Bases: table base vs live now. 7 paths moved since the table base (item 1: release/🔣️.json, release/🟦️.ts, green/🟦️.ts, green tests, fleet-fetch green-generation, setup tests, setup schema). 3-way merge (base = table base blob, ours = clone, theirs = live): 4 clean (base = live now, new = merged), 3 conflicts held → `conflicts.md`.
- Entry 🟨️.mjs eabfd0a656a1 and schema 5dea19faec69 on the sibling's bases bcc0133fc50c / 481629b89c16.
- 4 deletions (item 7 capture-rollback.test.ts/.json; item 1 prev-green.ts and its test).
- catalog.json: not in our set.
- Sibling: final manifest re-read after its in-place rebase (5 paths): no overlap with ours. service-verb (17 files): disjoint from ours.
- m13 revise_waiter: already live (🌡️host-capacity/🎫️gate/🧪️tests). m06 crate split: not in the set; its saved copies (repo-cli 🦀️.rs, admission and others' Cargo.toml) differ from both live and our clone; it goes with m06's return (saved-copy check, rebaseline) and needs a 3-way merge there.
- Result: `our-manifest-final.json`, 225 rows (221 writes + 4 deletes).

## To remove after the window
- Window clone (renamed 18:50:18 for the 36-character cargo root limit): `/private/tmp/claude-501/w` (old path `/private/tmp/claude-501/s/987926394926/scratchpad/window/clone`, now gone).
- Baseline copy for the failure classification: `/private/tmp/claude-501/b` (the first, partial attempt under `window/baseline` was removed).
- Old prepared clone: `/private/tmp/claude-501/s/987926394926/scratchpad/next-install/clone`.
- Left behind by the stopped background reinstall (18:44): `/Users/ueli/.local/share/semio/repo/reinstall.lock` (empty file); the installation itself is unchanged (generation 41db3ec74b40, binary from 06:32).
- Item 8 agent's short-root copy with a cargo build cache: `/private/tmp/claude-501/i8`.

## Item 7 out of this window (coordinator decision: 81+ live-stale scopes, far above ~25)
- 39 paths reverted to live in the window clone and removed from our set and the landing manifest; the window versions are kept in `window/item7-window-copies/`. Item 7 goes to the fast follow with the lock-step fix and a fleet-wide --all lock.
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/📥️capture/🟦️.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures/recovery.json`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🦀️.rs`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.json`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.test.ts`
  - removed (new in item 7): `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/changes.json`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.json`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.test.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🐍️oracle.py`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🔒️refusal.test.ts`
  - removed (new in item 7): `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🐍️oracle.py`
  - removed (new in item 7): `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🔣️.json`
  - removed (new in item 7): `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🟦️.test.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🟦️.test.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🟦️.ts`
  - reverted to live: `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔌️funnel/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/README.md`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔍️probe/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🦀️.rs`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🦀️.rs`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🧫️fixtures/🔣️.json`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🧪️tests/lock-preparation.json`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📌️pins/🔒️lock/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔄️refresh/🟦️.test.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🔐️lock-refresh/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🧭️membership/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🎯️acceptance/📋️orchestration/🟦️.ts`
  - reverted to live: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🌱️rust-host-lock-seed/🟦️.ts`

## 00:10 new failures traced (12-22)
- `🔖️register-flag.ts`, `🧓️stale-base.ts`: the JS twins of the Rust tests that item 2 rewrote still pinned the base-less put over a head. Both were rewritten in w to the Rust twins (head as base, ledger row, blob; held after a resume). 4/0 and 8/0. Landing manifest 458 rows (before: tmp/landing-manifest.before-twins.json).
- provision `🟦️extraction.ts`: 8/0 alone in w and b (load 64 in the sweep).
- import-landing `absolute-module.test.ts`: the same single failure in w and b, so it predates our changes.
- Cargo slot (cargo-jobs 0): asked the parent whether it may open with swap stuck at 3.6 GB.

## 01:15 ready rebase and notices (12-22)
- Sibling's ready rebase: `🚦️ready/🟦️.ts` 75b245c4c862 → eed9836b42b8, new row `🧾️stage-completion/🟦️.ts` 7552e224137a → aba6cc6a6bdd. In w: ready 76/0, step-overdue 22/0, stage-completion 11/0, degraded loop 7/0. Landing manifest 461 rows (before: tmp/landing-manifest.before-ready-rebase.json).
- Item 2 Rust in w: engine 242/0 (11 ignored), tiers 37/0.
- Notice for g1-m21 on the stage-completion assertion: blocker g1-server-1228. import-landing race: g1-server-1227.
- After the landing: send g1-m21 a ledger/blocker pointer to 1228 in the window report.
- 01:40 trampoline row rebased to live bcb3bf3541a6 -> clean 3-way merge 9f8dff330265 (merge-drift/0.*); trial check-ours run

## RESUME STATE: halted 12-22 ~01:55 on the coordinator's order (the user halted all work; Claude Code restarts)
Nothing was landed. No live write was made in this window apart from the earlier hand-landed fixes already listed above.

### Paths
- Window clone: `/private/tmp/claude-501/w` (sealed; run commands only through `S/next-install/make-clone.sh --run /private/tmp/claude-501/w/ …`).
- Baseline clone: `/private/tmp/claude-501/b` (refreshed from live outside the manifest at ~01:30, manifest paths reverted to their bases with `classify-failures.py --revert`).
- Scratch: S = `/private/tmp/claude-501/s/987926394926/scratchpad` (window files in `S/window/`, tools in `S/next-install/`).
- Landing manifest (authoritative): `S/window/landing-manifest.json`, 461 rows {path, base, new}; ticket copy next to this file. Earlier states in `S/window/tmp/landing-manifest.before-*.json`.
- Trial check manifest (adds `source` = window clone path): `S/window/tmp/trial-check-manifest.json`. `check-ours.py` on it at 01:40: "may land | 461 rows".

### Done
- Lock step for our scopes `.` and `🧰️framework`: 36 s and 33 s, second run byte-identical, only our changes (fixture-update crate, sibling's io-base64 line); both Cargo.lock in the manifest with live bases; bun.lock equal to live.
- Item 2 Rust in w: engine 242/0 (11 ignored), tiers 37/0. JS twins `🔖️register-flag.ts` 4/0 and `🧓️stale-base.ts` 8/0 rewritten to the decided rule.
- Sibling ready rebase in w and manifest: `🚦️ready/🟦️.ts` 75b245c4c862 → eed9836b42b8, `🧾️stage-completion/🟦️.ts` 7552e224137a → aba6cc6a6bdd; ready 76/0, step-overdue 22/0, stage-completion 11/0, degraded loop 7/0. Sibling's 44-file run: nothing new.
- Trampoline row rebased to live bcb3bf3541a6 → clean 3-way merge 9f8dff330265 (`S/window/merge-drift/0.*`, parse ok).
- Settled as pre-existing in live (identical in w and the refreshed b): dependency-capacity 5/4 + 1/1, refresh 18/1, first-ready 6/1, failure-log 11/2 (g1-m21's contradiction, blocker g1-server-1229, stays with m21; coordinator agreed). import-landing race: blocker g1-server-1227. Notice for m21 on stage-completion: blocker g1-server-1228 (mention in the window report).
- Coordinator decisions in force: cargo gate = 1 slot when memory_pressure ≥30% free and swapouts steady 2 min, close under 20% free or under 20 GB disk (the 3.5 GB swap-used rule is replaced); 1229 not settled in this window.

### Was running when halted (all stopped)
- Window fork agent aea7225cc16ca4246 (stopped with its 357 processes); orphaned test daemons in w and b killed. The fleet's own `compile-health` cargo (cwd `~/.l/3f08/s/compile-health`) is not ours and was left alone.
- Reclassification of the 139 rows affected by the stale baseline (`S/window/classify-re.log`, 41 lines done: 1 new, 9 passes now, 31 pre-existing). The one new row: `📚️library/🏗️build/⚙️operations/🧪️tests/🗜️runtime/🟦️.ts`: not yet traced. Old result: `failures.before-refresh.json`.
- First classification pass: `S/window/classify.log` (428+ of 487).
- Cargo part in the 1 slot (`S/window/rerun.jsonl`, `rerun-gated.log`): green: tiers, engine, engine-refresh, daemon, native, engine-follow, sidecars, framework (3/0), fixture-update (5/0), dashboard fleet (35/0). Exit 101 BEFORE the lock step (runs 20:29–23:22, "cannot update the lock file … --locked"), so they must be rerun now that the lock is done: dashboard terminal, terminal laws, native lock, command cargo request, ready, materialization, build, fleet-status workers reader, fleet-status. `repo-cli-check` (run 00:17, during the lock step) failed with `error[E0425]: cannot find function physical_grant in module super`: rerun first; if it repeats, trace it to its set before landing.
- Background guards stopped by this halt (restart them only on the coordinator's word): `hold-promotion.py g1-m21 …`, `hold-promotion-live.py g1-m06`, and the 10-minute `save-lost.py g1-m16 g1-m12 g1-m14 g1-m06` loop.
- `S/window/cargo-jobs` = 1, `rerun-jobs` = 2.

### Next step (in order)
1. Rerun repo-cli-check and the 9 crates that failed on `--locked`, through `S/window/rerun.py` under the gate above; trace any real failure to its set.
2. Finish the reclassification of the 139 rows (`classify-failures.py` against the refreshed b) and trace the new `🗜️runtime` row; finish the first pass (remaining ~59 files).
3. Only when no new failure remains and cargo is green: freeze the 461 sources (copy each `new` file from w to a frozen folder, set `source`), run `S/next-install/check-ours.py <manifest>` (exit 0), ask the sibling (local_619955e5-…) for its drift recheck, then land ONE batch with `S/next-install/land-ours.py` (order: sibling 39 → ours → role-state → service-verb → host-step → item 9).
4. Then the live smoke check (repo-cli check, drift check), capture with gate 2, install, trials on m10 and m16, promotion; g1-server adopts only the promoted native. Then the post-install duties in `S/window/log.md` ("To remove after the window", holds per origin and hour, second base-less audit, window report incl. blockers 1227/1228/1229).
