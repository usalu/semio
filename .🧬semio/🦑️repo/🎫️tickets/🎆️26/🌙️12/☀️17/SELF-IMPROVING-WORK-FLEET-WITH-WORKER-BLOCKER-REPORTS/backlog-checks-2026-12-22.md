# Backlog checks, 2026-12-22

Read-only analysis of `plan.json` (3092 rows; m08 2364, m14 411, m13 265, m02 38, m07 14) and the saved copies. Scripts and clones: `/private/tmp/claude-501/s/894398857286/scratchpad/backlog-sim/`.

## 0. Act first: the hub healer is overwriting unpublished worker edits

- The hourly "puts" on en1998 `Cargo.toml` come from the hub's disk sweep (`🔁️replica/🧷️sidecars/🚑️healer/🧹️disk-sweep/🟨️.mjs`, action `sweep-worker-disk`). It asks the authority to republish the hub's content with the worker's content as `base`, and every receiver applies that.
- The `older` proof ("only revert content the fleet once held") was written to the hub's tree at 12-22 07:05:07. The running sidecar (PID 85588) started at 06:35:05, so it most likely still runs the old code. Evidence: of the requests at 09h, 11h, 13h and 14h, 17 of 36, 22 of 26, 29 of 33 and 13 of 14 name a `from` content that no journal row ever carried. The current code would answer `unproven`.
- Since the sweep reads manifests only, it has asked to overwrite the exact saved bytes of 14 m08 and 7 m14 `Cargo.toml` files (`backlog-sim/sweep-hits.json`).
- Remedy (not done here): restart the hub's healer sidecar, or stop it until the backlogs are published.

## 1. Junk (226 rows, 171 unique paths)

Method: `git -c core.ignorecase=false -c core.excludesfile=/dev/null check-ignore --no-index -v` from the live root (`.git/info/exclude` holds no rules). The replica compiles the same root `.gitignore` (`compileIgnoreV1` in `🚧️boundary/🟦️.ts`) and adds two code rules: `LocalOnlyPolicy` (`🗑️generated`, `.cache/f`) and `LitterPolicy` (`.DS_Store`, `._*`), both in `🚧️boundary/🧬️schema/🔣️.json`.

| pattern | rows | ignored? | rule |
|---|---|---|---|
| atomic temp names (`.858d2ab`, 7 hex) | 18 | yes | `.gitignore:639`; 11 hex by `:691`. 6, 8-10 hex are not covered (none occur) |
| `.DS_Store` | 6 | yes | `.gitignore:63` and `LitterPolicy` |
| `*.tmp` | 3 | yes | `.gitignore:433` |
| `xtest.jsonl.lock` | 1 | yes | `.gitignore:701` (blockers folder only) |
| `Cargo.lock` | 198 | **no** (143 paths) | intended: all 143 are git-tracked and exist on live. Only `**/📦️packages/**/Cargo.lock` is ignored (`:612`) |
| `*.log` | 0 | yes (probe) | `.gitignore:436` |
| `🗑️generated` | 0 | yes | `.gitignore:19` and `LocalOnlyPolicy` (the code rule also covers `🔖️*/` and fixtures, where negations `:204`/`:628` re-include it for git) |

**No rule is missing.** Do not add `*.lock` or a `Cargo.lock` rule. The defect is in the classifier: `classify.py`/`classify2.py` `junk()` counts `.lock` as junk and must exempt `Cargo.lock`. The other 28 paths are ignored and should be dropped from the backlog.

## 2. Overlaps

82 paths sit in more than one backlog: **0 identical, 82 differ** (30 sources, 52 `Cargo.lock`).

### 2a. Differing sources and tests (30)

| area (first 5 segments) | rest of path | origin and edit time (12-DD HH:MM) |
|---|---|---|
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m13 22 11:26; m14 22 13:36 |
| `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human` | `conformance.test.ts` | m08 21 22:33; m13 21 21:15 |
| `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract` | `🖥️app-surface/🪟️manifest-and-media/🦀️.rs` | m08 22 09:15; m14 22 13:17 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m08 22 08:01; m14 22 10:51 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m08 22 12:32; m14 22 10:51 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m08 22 08:37; m14 22 10:51 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m08 22 09:17; m14 22 10:51 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108` | `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | m08 21 02:52; m14 22 10:51 |
| `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | `-` | m13 22 09:23; m14 22 13:06 |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned` | `🧬️protocol/📦️packages/🦀️rust/🦀️.rs` | m07 22 08:04; m08 22 07:00 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr` | `🦀️.rs` | m08 22 05:13; m14 22 06:48 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` | m13 22 13:31; m14 22 12:54 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts` | m13 22 10:37; m14 22 06:08 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts` | m13 22 10:37; m14 22 06:09 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` | m13 22 10:37; m14 22 06:08 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | m13 22 09:23; m14 22 13:20 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer` | `🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts` | m13 22 09:23; m14 22 06:02 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` | m08 22 08:38; m14 22 06:48 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🎮️command/📥️admission/🦀️.rs` | m13 22 09:28; m14 22 08:37 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🦀️.rs` | m13 22 12:43; m14 22 12:43 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧩️composition/📬️publication/🦀️.rs` | m08 20 20:29; m14 22 08:38 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧪️tests/🔬️app-typed-command-full-operation/🚫️cancellation-publication-boundaries/🦀️.rs` | m13 22 09:28; m14 22 09:15 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs` | m13 22 09:28; m14 22 08:13 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧵️instance/🔌️plugin-app-impl/🦀️.rs` | m13 22 09:06; m14 22 06:48 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | m08 20 23:51; m13 22 01:37 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` | m13 22 09:28; m14 22 08:37 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧵️retained-command/🔄️full-operation/🦀️.rs` | m08 22 07:00; m13 22 09:28 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` | `🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` | m08 20 18:53; m13 22 09:28 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl` | `✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` | m07 22 13:21; m08 22 13:26 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts` | m08 21 22:10; m13 21 22:29 |

### 2b. Differing Cargo.lock (52)

| area (first 5 segments) | rest of path | origin and edit time (12-DD HH:MM) |
|---|---|---|
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer` | `Cargo.lock` | m08 22 02:48; m14 22 08:39 |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | `-` | m08 22 02:48; m14 22 10:01 |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation` | `Cargo.lock` | m08 22 02:48; m14 22 08:40 |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | `-` | m08 22 02:48; m14 22 10:01 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d` | `Cargo.lock` | m08 22 02:48; m14 22 08:14 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d` | `Cargo.lock` | m08 22 02:48; m14 22 08:44 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap` | `Cargo.lock` | m08 22 06:59; m14 22 08:47 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d` | `Cargo.lock` | m08 20 23:19; m14 22 08:47 |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d` | `Cargo.lock` | m08 20 23:19; m14 22 08:48 |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | `-` | m08 20 23:19; m14 22 10:02 |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d` | `Cargo.lock` | m02 22 08:54; m08 20 23:19; m14 22 08:49 |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d` | `Cargo.lock` | m02 22 08:54; m08 20 23:19; m14 22 08:49 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim` | `Cargo.lock` | m02 22 11:03; m14 22 10:02 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list` | `Cargo.lock` | m02 22 11:04; m14 22 10:02 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep` | `Cargo.lock` | m02 22 11:04; m14 22 10:02 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw` | `Cargo.lock` | m02 22 11:07; m08 22 06:02 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic` | `Cargo.lock` | m02 22 11:08; m08 22 06:02 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain` | `Cargo.lock` | m08 21 13:56; m14 22 10:03 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap` | `Cargo.lock` | m08 21 08:56; m14 22 10:03 |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | `-` | m08 20 23:19; m14 22 10:03 |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs` | `Cargo.lock` | m08 21 13:56; m14 22 10:03 |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d` | `Cargo.lock` | m08 20 23:19; m14 22 10:04 |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d` | `Cargo.lock` | m08 20 23:19; m14 22 10:04 |
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d` | `Cargo.lock` | m13 22 07:55; m14 22 10:05 |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout` | `Cargo.lock` | m08 22 06:36; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/Cargo.lock` | `-` | m08 22 09:39; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` | `-` | m08 22 11:59; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990` | `Cargo.lock` | m08 22 10:10; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599` | `Cargo.lock` | m08 22 09:39; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997` | `Cargo.lock` | m08 22 11:55; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798` | `Cargo.lock` | m08 22 11:03; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991` | `Cargo.lock` | m08 22 09:39; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992` | `Cargo.lock` | m08 22 09:39; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805` | `Cargo.lock` | m08 22 09:39; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757` | `Cargo.lock` | m08 22 12:00; m14 22 10:06 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993` | `Cargo.lock` | m08 22 09:39; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994` | `Cargo.lock` | m08 22 09:39; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108` | `Cargo.lock` | m08 22 10:02; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996` | `Cargo.lock` | m08 22 09:39; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995` | `Cargo.lock` | m08 22 09:39; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999` | `Cargo.lock` | m08 22 09:39; m14 22 10:07 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998` | `Cargo.lock` | m08 22 11:56; m14 22 10:07 |
| `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural` | `Cargo.lock` | m02 22 11:09; m08 21 21:32; m14 22 10:07 |
| `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling` | `Cargo.lock` | m08 22 05:50; m14 22 10:08 |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | `-` | m08 22 02:52; m14 22 10:08 |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model` | `Cargo.lock` | m08 22 02:52; m14 22 12:59 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx` | `Cargo.lock` | m08 22 02:52; m14 22 10:10 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx` | `Cargo.lock` | m08 22 02:52; m14 22 10:10 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff` | `Cargo.lock` | m08 22 02:52; m14 22 10:10 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio` | `Cargo.lock` | m08 22 02:52; m14 22 10:11 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio` | `🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | m08 22 06:36; m14 22 10:11 |
| `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge` | `Cargo.lock` | m08 22 05:24; m14 22 10:17 |

## 3. m08's clashes under 🔁️replica and 🎣️tiers (6 files)

`live` = g1-server 05:45 version. Paths are below `🤝️shared-worktree/`. None of m08's six files can be taken whole, and none is wholly obsolete except the old expectations in `replay-history`.

| file | judgement |
|---|---|
| `🔁️replica/🟦️.ts` | FIX live lacks (three of them), one partly superseded |
| `🔁️replica/🛬️materialise/🟦️.ts` | FIX live lacks |
| `🔁️replica/🛬️engine-follow/🦀️.rs` | FIX live lacks (Rust parity); test module file missing |
| `🔁️replica/🧪️tests/🧬️replay-history.ts` | superseded, except one env line |
| `🎣️tiers/🧪️tests/🟦️.ts`, `🐍️.py` | vectors of the fixes; keep both sides' tests |

### 3.1 Ancestry hold on an uncommitted head (fix, live lacks)
Live `materialise/🟦️.ts`: `if(base===short||reassert)return false;` lets a put roll back uncommitted local work to committed bytes.
m08: `if(reassert)return false; ... headCommitted=...; if(base===short&&headCommitted)return false;`
`engine-follow/🦀️.rs` adds `rolls_back_uncommitted(...)` and `if !restoring && rolls_back_uncommitted(..) { return keep_local(..) }`; live Rust has no ancestor hold at all. It declares `#[path = "🧪️tests/🦀️.rs"] mod tests;`, and that file is neither on live nor in the saves.

### 3.2 Edit on top of the head (fix, live lacks)
m08 adds `headEditVerdictV1` / `heldOverV1`: `onHead` bypasses the replay, blind-stale, unproven-revert and stale-stamp checks (`!revert&&!onHead&&...`). Live still runs all four for a file newer than the applied head. Live added `putBaseVerdictV1`, `keptReapply` and `keptBurst` around the same code, so merge by hand.

### 3.3 Held conflicts (fix, live lacks)
Live `disagreeing`/`requeue` enqueue every path whose hlc differs, held conflicts included; m08 skips them (`keptOpenV1`). Live checks `conflictedV1` only after the replay, blind and stale branches (which can replace the file); m08 moves it to the top of the loop.

### 3.4 Content bulk guard (partly superseded)
m08 `bulkHeldV1` holds more than 50 puts of already-replaced contents at publish time. Live has `keptBurstV1` (burst of reverted files, clash path only). Related aim, different trigger; live has no publish-side bulk guard.

### 3.5 `base` removed from `baseGuardVerdictV1` / `base_guard_verdict` (regression as written)
m08: `if(published)return "apply";` instead of `if(local===base||published)`. Live has two callers m08 does not touch that pass a real base: `🧳️change-sets/🚦️gate/🟦️.ts:67` and `engine-follow/🧳️sets/🦀️.rs:37` (`member.base`). Do not take this change, or set members lose "local equals base, apply".

**Publishing hazard:** m08's `🎣️tiers/🟦️.ts` and `🦀️.rs` are `on-top` in the plan and carry the new signatures, while their callers are held. Rust would not compile. TS would run with shifted arguments (`materialise/🟦️.ts:165` passes `null` as `incoming`). `ancestorPutVerdictV1` also gains `headCommitted`. These files must be merged together with the six.

### 3.6 replay-history
Live changed the expectations (over a never-applied head: `events` 0, held) and added `core.fsmonitor=false`; m08 still expects 1. Only m08's `env:testGitEnvironmentV1()` is worth keeping.

### 3.7 Missing re-export (found on the way)
m08 adds `testGitEnvironmentV1` to `🏃️process/🧪️testing/🧰️toolchain/🟦️.ts`, but 18 of its test files import it from `🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts`, which does not re-export it (not on live, not in any backlog). Those imports fail until the name is added there.

## 4. en1998 completeness

Clone `backlog-sim/wc-en1998` = live, with `📕️norm` cloned and only m08's en1998 files applied (`make-en1998.py`); `../precapture/check-imports.py` plus `refs.py` (named TS imports, `include_str!`, Cargo `path`).

| state | unresolved imports/mods |
|---|---|
| live | 4 |
| + the 981 plan files | 9 |
| + the 9 files fetched into m08's saves (`fetched-missing.json`) | 4 (the live ones) |

- The 981 rows alone are **not** closed. They need `🧬️schema/🕳️inputs/🦀️.rs` and `{🔣️.json,🟦️.ts}` of the mutations `✏️change-bearing-offset-m`, `✏️change-bridge-bearing-offset-m`, `✏️change-building-ns-gamma-a`, `📍️change-isolation-system-offset-m` (under `🧬️mutations/*/🧬️schema/`). These 9 are saved but not rows of `plan.json`: add them.
- The 4 left are old: `👁️viewer/🟦️.ts` and `✏️editor/🟦️.ts` import `🪟️windows/{🧊️viewport,📈️diagrams}/🟦️`, missing on live too.
- One `include_str!` is missing: `📕️norm/📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json`, used by `🧬️schema/🧪️tests/⚖️compliance/🦀️.rs`. It is on neither live, the saves nor the journal: read it from m08.
- No other backlog file is needed by these checks. They do not compile Rust, so symbol-level dependencies are unproven.

## 5. The hub's hourly Cargo.toml puts on en1998

(a) **Writer:** the disk sweep of section 0 (policy: `intervalMilliseconds` 300000, names `Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`, origin `g1-server`). No manifest generator is involved: the hub files' mtime/ctime are 12-18, 12-20 and 12-22 04:57, so nothing rewrote them at the put times. The audit `v1/fleet/heal/audit/g1-server-held.jsonl` has a `requested` row at each put.

(b) **Bytes:** identical on every put, equal to the previous head; no alternation. Only `base` varies (the worker's disk content).

| path below en1998 | hub sha (every put) | `base` | peers asked for | times |
|---|---|---|---|---|
| `📦️packages/🦀️rust` | 96bbf28b | 3f16ae89 | m01, m04 | 05:02 06:02 07:06 |
| `…/🧬️schema/🔺️diff/📦️packages/🦀️rust` | 8eb3aeb7 | 19028cc0 = m08 saved | m08 | 05:02 06:02 07:06 |
| `…/📐️formulas/📇️catalogue/📦️packages/🦀️rust` | 6e060ab9 | 3f196c7d = m08 saved | m08 | 13:00 14:01 |
| `…/📐️formulas/🧪️tests/🔬️worked-examples/📦️packages/🦀️rust` | 27e14fa6 | a0076fa5 (m08, 12-17) | m08 | 09:04 11:04 13:00 |

(c) **Derivation:** nothing is derived from a tree. The sweep republishes the hub's own file bytes, so it necessarily lacks m08's additions. There is no generator to dry-run on `wc`.

(d) **Cargo.toml that clash with m08's copies** (by content; `plan.json` shows all three as `on-top` with empty `liveMovedBy`, because m08's mtimes are later than the puts):

| path below en1998 | m08 sha (mtime) | m08 adds over live |
|---|---|---|
| `📦️packages/🦀️rust/Cargo.toml` | 3b252ed5 (13:05) | `semio-s-artifact-norm-en1998-mut-silos-tanks-tank` |
| `…/🔺️diff/📦️packages/🦀️rust/Cargo.toml` | 19028cc0 (13:46) | `semio-framework-async-macros` |
| `…/📐️formulas/📇️catalogue/📦️packages/🦀️rust/Cargo.toml` | 3f196c7d (13:05) | the `…catalogue-evaluators` and `…catalogue-inputs` crates |

Publishing m08's three is correct (hub bytes are the older ones), but after section 0 is dealt with.
