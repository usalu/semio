# Dependency lock step: fast, resumable, honestly reported

Built and measured in a guarded clone. Nothing was written to the live tree except this report; no git writes; no cargo ran. Deliverables: `/private/tmp/claude-501/s/894398857286/scratchpad/ff/lock/manifest.with-item7.json` and `/private/tmp/claude-501/s/894398857286/scratchpad/ff/lock/new/`.

## Result

| `repo dependencies lock --all` | before | after, first run | after, second run |
|---|---|---|---|
| outcome | exit 1, aborted at the 1800 s bound, nothing sealed | exit 0, 6/6 scopes locked and sealed | exit 0, 6/6 skipped as sealed |
| whole command | 1832 s | 155 s | 163 s |
| start to last Bun scope | more than 1802 s | 69 s | 96 s (ownership walk and projection only) |
| staging 1523 inputs | 461 s | 0.9 s | none |
| six installers | one at a time, about 90 s of fences around each | 16.7 s wall, 5 at once | none |
| Cargo entry check, 244 workspaces (new) | none | about 56 s including discovery | about 70 s |

Per scope after (first run): `.` 3.3 s, teaching 4.8 s, hub 8.0 s, s 10.0 s, mit-bestand 11.8 s, semio-tech 10.0 s. The host was loaded (load average 35 to 65) during every run, so absolute numbers are upper bounds.

The goal (the fleet-wide lock run of item 7 fits well inside the bound) holds for the Bun part with a large margin. The full Cargo refresh of item 7 was not measured: cargo pending.

## Cause

Two costs, not one. The analysis named the repeated group replay; the measurement also showed that staging the inputs alone took 461 s, because every file and its directory were flushed to the disk image one by one.

## Design

- Fence: one byte hash of every input a scope read (Source manifests, patches, Source lock, staged copies) after staging, and one more before publication. A difference refuses that scope and names the files (EN and DE). This replaces the store, custody, Source endpoint, retention record and group replay fences.
- Kept once per run: the unready-source relation check before staging. Kept per published scope: store and ownership recheck, the ancestor check and the conditional file publication.
- Per scope: each scope is published and sealed as soon as its installer and fence succeed. The seal holds the digest of its inputs without the lock file, the published lock digest, the recipe and the runtime. `allOutputsBeforeFirstPublication` is gone.
- Failure: an installer or fence failure does not stop the other scopes; an unresolved publication does. The first failure is thrown after all started scopes settled.
- Parallelism: `min(8, cores/2, available memory/1.5 GiB, scopes)`, using the existing `hostAvailableOrFreeBytesV1`.
- Staging: plain exclusive-create writes into a fresh root, no flush. The stage is scratch that the fence verifies and a rerun recreates.
- Bound: only "no scope settled for 600 s". The 1800 s wall-time bound is removed.
- Progress: scope count, sealed and pending, inputs and bytes staged, and per settled scope N of M, packages, bytes and seconds.

## Coordinator additions

1. `Declared current lock scope required`. Cause: `--scope 🧰️framework` names a Cargo workspace without `package.json`, and the live lock command only knows Bun scopes. It now skips the Bun part for such a directory and runs its Cargo check (verified through the real CLI, exit 0). Any other scope without a lock is refused in EN and DE with the remedy (the owning scope, or the declared scopes), exit 2. Vectors and oracle cover both.
2. Root `Cargo.lock` unchanged. Cause: the live lock command never touched Cargo. `cargoLockGapsV1` reads manifests and lock as text and names missing path packages and missing dependency edges; `lock` then refreshes only workspaces with gaps through the existing `ensureRepositoryCargoLockV1` with `refresh`, continues past a failing one, and refuses if gaps remain. **The cargo call itself is cargo pending: it never ran.** Version requirements are not judged.
   - On the clone of live: root lock lacks `semio-os-mcp-tools-gateway` edges to `semio-framework` and `semio-os-shell`; hub also lacks the `semio-os-shell` package.
   - The gisterrain gap (`semio-os-channel-projection`) equals what real cargo added in the install window.
   - 18 of 244 workspaces show gaps, two standalone ones with about 190 to 200. `--all` will try to refresh all 18; the offline and registry guard may refuse some.
3. Proposal only, see below.

## Follow-up 1: the pure check against cargo's stale list

This supersedes what "Coordinator additions" point 2 says about `cargoLockGapsV1`: it is replaced by `cargoLockFindingsV1` in `🔒️lock-run/🦀️cargo/`, and the lock step no longer decides anything by it.

### Why 18 of 244 against the sibling's list

`window/stale-scopes.json` has 201 rows, 150 of them `live-stale` (not 81). The first check differed for four reasons: it looked only at 244 declared owners (there are 297 lock files with a manifest); it knew only missing packages and missing edges; it ignored removed dependencies, unreachable rows and versions; and it judged against a tree that has moved on.

| class in the sibling's rows | rows | example | pure check now |
|---|---|---|---|
| packages added | 42 | `✏️s/🔌️plugins/🀄️wfc` | `missing-package`, or `unlocked` for a registry crate |
| packages removed | 29 | `…/🀄️wfc/🏭️bridge` | `extra-package` (no member reaches the row) |
| edges added | 148 | `✏️s/🔌️plugins/🀄️wfc` | `missing-edge` |
| edges removed | 37 | `…/🀄️wfc/🏭️bridge` | `extra-edge` |
| version changes of a path package or a requirement | 0 in this list | | `version` |
| versioned edge rewritten (`syn 2.0.119` to `syn`) | 2 | `…/📸️jpg/🔮️oracles` | follows from a second version appearing or leaving; not a finding of its own |
| fixture-crate lines (item 8, not landed) | 152, 46 of them item 8 only | `…/✒️writer/🏭️bridge` | current today, because live manifests do not declare those edges yet |
| unresolved by cargo | 2 | `…/🧿️semio` | judged from text; the reason cargo failed is left to the probe |
| fixed since | 30 rows | `✏️s/🧑‍💻dev/🌊️flow` | judged against today's bytes |

Classes the list does not name but the comparison exposed:

- **Dead lock files (4):** the manifest has `[package] workspace = …`, so cargo reads the root lock and never this file (`foreign-lock`).
- **Automatic members:** a path package inside the workspace directory is a member (development and optional dependencies locked) only when its own workspace is this one. `✏️s` has nested plugin workspaces where this matters.
- **Workspaces nobody declares:** 51 lock files belong to their own workspace but are not repository owners (bridges, guests, probes); 45 of them had findings. Item 7's lock step would never write them, and its refusal would name a command that does nothing for them. The merged step covers them.

### Measured against cargo

The check ran over the sibling's 299 lock list on today's live tree, edge by edge against cargo's predicted change minus what is already applied. Of the predicted changes still open, 7998 are found. 363 are not: 360 are item 8 lines that today's manifests do not declare, 1 was fixed since (the manifest declares the edge again), 2 are the `syn` rewrite above. So no class that is visible in the two texts is missed.

In the other direction, the 86 workspaces cargo called current give no finding. 9 it called current do: 3 are dead lock files, the rest trace to manifests edited after the verdict (for example `semio-os-command` at 05:13, missing `semio-framework-pack`). The tree cargo judged no longer exists, so this is evidence, not proof. Today 100 of 297 are current by the check.

### Only cargo can decide (cargo-pending `--locked` probe)

- which version and which further packages a new registry dependency brings (`unlocked` says only that one is needed);
- optional dependencies of a registry crate switched on or off by a changed feature request: its manifest is not in these texts, so **a scope can look current and still be refused**;
- git and source changes, yanked versions, a `[patch]` that no longer applies, a change of lock format.

The weak-feature rule (`x?/y` still locks `x`) and the automatic-member rule follow cargo behaviour as read from its lock files and from memory, not from a cargo run here.

Therefore "item 7 must not break a build on a scope the check calls current" holds by construction, not by the check: the lock step probes and writes every lock workspace whatever the check says. The check is progress and explanation.

## Follow-up 2: one set with item 7

`/private/tmp/claude-501/s/894398857286/scratchpad/ff/lock/manifest.with-item7.json` holds this work plus item 7's 39 paths. The only overlapping path is `⌨️commands/🟦️.ts`; all 39 item 7 bases still equal live. The merged command does, in order:

1. finds the lock workspaces (`--all`: a walk for `Cargo.toml` plus `Cargo.lock`; `--scope`: that directory);
2. runs the Bun lock (fence, seal, parallel installers), skipped only for a Cargo workspace without `package.json`;
3. reports the pure findings, N of M;
4. runs item 7's `lockCargoWorkspacesV1` (membership and every owner's lock);
5. refreshes the remaining lock workspaces through `ensureRepositoryCargoLockV1`, continuing past a failure.

Item 7's `[dependencies lock]` console line is now a text in both languages. Step 4 still stops at its first failure, and then step 5 does not run.

The two incremental test rows are the ones from `manifest.after-fsmonitor.json`. `check.py` reports drift on exactly those two until the fsmonitor set has landed. The clone tests used the pre-fsmonitor bytes of these two files, because the fsmonitor sources are not in live.

### Tests with everything applied

- Item 7's `🧷️locked-arguments` vector test with its oracle, its spawn-sites test and the commands test: 11 pass, 0 fail.
- New module and Cargo check tests: 14 pass, 0 fail (every finding class, requirement forms, the directory walk; independent Python oracle).
- The same suite as before: 242 pass, 28 fail. 27 are the failures of the unchanged tree. The other one (`bun: rendered flags are known to the real tool`) comes from the repo's `bun` shim in a fresh clone; with the real bun first on `PATH` it passes (6 of 6).
- Item 7's tests that run real cargo (`refusal`, cold registry) and its Rust tests did **not** run.
- Walk and report over all 297 locks: 38 s and 28 s on the loaded host.
- The merged `lock` command was never run end to end: step 4 needs cargo.

## Files

`manifest.with-item7.json` is the only set to land. I removed the older `manifest.json`: its command file now needs item 7, so it could not land alone. `manifest.after-fsmonitor.json` predates these follow-ups; use it only for the two incremental test rows, which are already copied into the combined set.

Batch 1: dependencies lock-run: policy, texts, fence, seal, width, scheduling and Cargo lock findings

| path | base | new |
|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🧬️schema/🔣️.json` | absent | 637535c15a06 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/📖️texts/🔣️.json` | absent | 9af5e51bce1e |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🟦️.ts` | absent | b7c18918b75c |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🦀️cargo/🟦️.ts` | absent | 9fa65ee5680f |

Batch 2: dependencies lock: per-scope fence, seal, parallel installers, settled-scope bound, with their laws

| path | base | new |
|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🧪️tests/🔣️.json` | absent | e9ae4a829aab |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🧪️tests/🐍️.py` | absent | 471bbadf5585 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🧪️tests/🟦️.ts` | absent | 7d3a08d2593d |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧬️schema/🔣️.json` | df62aff2d949 | 491ea66137aa |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🟦️.ts` | 9b34afdae418 | f7688fb230f5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/💾️storage/🟦️.ts` | e1a46e2362d2 | 0e7ee7063409 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🔣️.json` | a21340383bf1 | a320988f47b0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🐍️.py` | d289852f4c5c | 12cb8999ab56 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🟦️.ts` | 91a541b4dccf | cdea34be12c2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧬️schema/🔣️.json` | 061c1c2ceb60 | 383eae371df2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts` | e013f1023b2e | 872672e1bbeb |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/lock-bound.json` | 22d3496b713d | aac1af05cfef |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/lock-bound.test.ts` | 7ebc18b5f49a | 50292855d62e |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧬️schema/📥️install.json` | f2cc35224641 | 159ba48aa4b7 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` | fd72e2c43cf9 | 0e016d1b820f |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/🔣️.json` | ba471df44e53 | eb09a5dc8217 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/🟦️.ts` | 10b93d00ad72 | 752cc3e3e152 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🔣️.json` | 495b81ff9736 | 2eaf760c8d7e |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` | 3ce7ba005949 | e8a6fc9ad861 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🦀️cargo/🧪️tests/🔣️.json` | absent | 44c74ff94273 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🦀️cargo/🧪️tests/🐍️.py` | absent | eb3159b0f3b2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-run/🦀️cargo/🧪️tests/🟦️.ts` | absent | af60ed9efa48 |

Batch 3: item 7: a build never rewrites Cargo.lock, merged with the lock step command

| path | base | new |
|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📥️capture/🟦️.ts` | 643d011705e8 | 686dd5e92311 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts` | 75b2d3465852 | 31950b5b7b11 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures/recovery.json` | b0ab435a3a44 | 57194b25c1b6 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts` | 9a997710dd34 | 89065c2df6d9 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🦀️.rs` | 171e96b689c6 | c02a177ef8e1 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.json` | 4b0c96c7ae4d | absent |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.test.ts` | 4d27248fcb03 | absent |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/changes.json` | absent | 97968ee8d886 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.json` | 14fb3c8fa187 | 4a0a46b15914 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.test.ts` | c394e306b65d | 1e0aee175503 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🐍️oracle.py` | 5fe0d82df99b | 825790bb249b |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🔒️refusal.test.ts` | 263fbd4f81ca | bebb39aaddc3 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🐍️oracle.py` | absent | 4ce3e1551650 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🔣️.json` | absent | d14b52aa2a30 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🟦️.test.ts` | absent | 49bec8001e00 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🟦️.test.ts` | 9793b2dde239 | 57ef110a532a |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json` | 7c7510b7c42d | ac4d54d476e2 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts` | dc4b842a2286 | e5a44e967236 |
| `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🟦️.ts` | 4b1991be723c | fe04df3c0ddb |
| `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔌️funnel/🟦️.ts` | 8d2d17e5fc3c | 08bb1b7350d2 |
| `🧰️framework/🛍️products/🦑️repo/README.md` | 2b70754abeff | 2ce231a1ed82 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔍️probe/🟦️.ts` | 64f0d2c01bbd | 19e5b4d01c31 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts` | 9ee359ecd0e2 | f7d717922410 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🦀️.rs` | 419d461ffd2a | 3bd2dc475b4c |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🦀️.rs` | 1b2a8e36ebc1 | 24e30ddf7f45 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🧫️fixtures/🔣️.json` | 0af8cb36070a | 650ce31d5211 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🧪️tests/lock-preparation.json` | 85df098eb539 | 0ff2357bb838 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` | abfb0d5cd961 | 04286fcae983 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📌️pins/🔒️lock/🟦️.ts` | e0c0845ad0d0 | f7e6e4973df9 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts` | 472b172ebba4 | 07a1296a83f9 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts` | 485a6cb8c61b | a27026f728fd |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` | 0e5b9bcff572 | 76e149cfde31 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔄️refresh/🟦️.test.ts` | ce87ff61944c | 2e28350a429d |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` | 99220e3421b9 | 82d884c8d620 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🔐️lock-refresh/🟦️.ts` | 08338d7dc9e7 | aa67e1a60d43 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🧭️membership/🟦️.ts` | 2860a2c4c638 | 849528b162b1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🎯️acceptance/📋️orchestration/🟦️.ts` | 010069dbf1d9 | df64a87c1e24 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🌱️rust-host-lock-seed/🟦️.ts` | c465f7dd734b | 28166802d36e |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts` | f4327371d48c | b5d8f514cd16 |

## Tests of the first round

- Fourteen dependency and concurrency test files, plus the new one after: before 229 pass, 27 fail; after 241 pass, 27 fail. The failing test names are identical, so all 27 also fail on the unchanged files; the 12 extra passes are the new module's tests.
- After the last edits: lock-run, commands, lock-bound and incremental 37 pass, 0 fail; the Store lock command law 1 pass, with all modes including the new `resume` mode (real function: second scope fails, second run installs only that one).
- That law was not runnable as written (missing ports `javascriptDependencyAnchorKeptV1`, `sayCachingV1`, `refuseCachingV1`); repaired. Its `installer-second`, `output-second` and `source-drift` vectors now expect one published scope; `source-drift` edits the second scope's manifest.
- Independent oracle: `🔒️lock-run/🧪️tests/🐍️.py` (fence, seal, resume, width, staging, step selection, scope refusal, Cargo gaps with `tomllib`).
- Strict parse of every changed TS file: ok.
- The reading test needs a ticket folder under `.🧬semio`, and the oracles need the provisioned test Python; both were copied into the clone.

## Rust-affecting and cargo pending

- `🚦️concurrent/🧬️schema/🔣️.json` is read by `include_str!` in the doctor dependency probe: `lock.maximumMilliseconds` and the text `lockWallTime` are removed, `lockNoProgress` reworded. The probe does not read them; rebuild only.
- `🗂️schema-document-index/…/📚️library.json` gained the lock-run schema id and is read by the DSL derive.
- Cargo pending: the Cargo refresh call, any Rust build of the two points above.

## Risks and open points

- A seal now means "this lock was published from these inputs". The old receipt was written only when a second look reproduced the published lock; if a Bun lock is not idempotent, the difference now waits until an input changes.
- The byte fence covers the files a scope read, not the set of workspace members. A member added mid-run is left to the per-publication ownership recheck and otherwise to the next run, whose input digest then differs.
- The live `🎓️teaching/bun.lock` is stale: old and new code both produce 569998 bytes against 469620 live.
- The dependencies cache image asks for 27890 MiB free before it is created; the first run in a fresh clone was refused at 27809 MiB.
- The ownership walk dominates what is left (about 50 to 100 s, also before a scope refusal). It is the next target.
- The repo CLI runs a sealed snapshot: the first call after a change still runs the old code unless it is promoted first (`SEMIO_REPO_SEAL=promote`).
- The no-progress bound starts with the run, so ownership walk, projection, staging and the first installer must fit in 600 s. The Cargo step has no bound of its own.

## Proposal (not built): treat `Cargo.lock` as derived in the replica

Rule: on a clash of a `Cargo.lock`, do not merge text. Keep the published version, mark the scope stale, and run the lock step for that scope.

| point | assessment |
|---|---|
| determinism | Path edges are a pure function of the manifests. Registry rows are not: a new dependency resolves against the index state of that machine and moment. Keep the existing guard: an automatic rerun may add or drop path rows only; any registry or git change is refused and needs one deliberate run. |
| latency | Gap detection costs under 2 s per root lock. A cargo refresh costs far more and needs the cargo slot, so the lock is stale for that time and `--locked` builds refuse. |
| network, offline | Path-only refresh works offline. New crates need a warm registry or network; offline machines must refuse, not guess. |
| who reruns | Exactly one writer per scope: the lock keeper, holding a fleet claim on the scope. Others only detect and wait. If every machine reruns, they ping-pong, which is what item 7 found between two machines with different unpublished manifests. |
| loops | Rerun only when the digest of the published manifests of that scope changed since the last lock (the seal of this work, applied to Cargo); write only when bytes differ; never rerun because of the lock file's own change. Unpublished local edits must not feed the shared lock. |

Alternatives:

- Three-way text merge per `[[package]]` block (what was done by hand in the window): fast, offline, no cargo; but it can produce a lock no resolver would write and needs `--locked` verification afterwards. Good as a fallback when no cargo slot is free.
- One lock keeper machine, all others never write the lock: simplest and deterministic; a manifest edit elsewhere waits for the keeper.
- A lock per machine, publishing only from the keeper: no clashes, but builds on different machines may differ.
- Split the root workspace: fewer clashes, large structural change.

Recommendation: single keeper per scope plus derived-on-clash, with the path-only guard, and the block merge only as a manual fallback.
