# Workspace member drift, 2026-12-16 (investigation, no code change)

## Verdict on the two rules
The guard (`workspace-membership-audit.py`) and the generator agree. Both decide ownership from `package.workspace` of the crate manifest (generator: `selectPlan` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`; rule unchanged since 2026-10-01). Proof: a read-only probe (`🗑️generated/claude-1214/probe.ts`, `discoverCargoWorkspaces` plus `cargoWorkspaceMembers`) on the current disk reports the kernel crate, the pixels companion and `repo-cargo-out-of-space` as members of the root workspace `.` and of none of the framework workspace. All three declare `workspace = "<path to repo root>"`. The guard's rule is correct. The generator is also correct for the manifests on disk.

## What the drifted state is
The drifted `members` lists equal the committed `HEAD` pair: HEAD `🧰️framework/Cargo.toml` lists kernel and pixels companion as members and HEAD `Cargo.toml` lists neither. In HEAD both crate manifests say `workspace = "../../../.."` and `"../../../../../.."` (framework). The move to the root workspace (`../../../../..`, `../../../../../../..`) is uncommitted (kernel manifest mtime Dec 12 22:43; out-of-space crate untracked). So the drift reinstalls the pair a generator would write for the old (HEAD) ownership, and rewrites both files in the same second, as a generator does (07:41, 07:44:44, 07:54:33).

## Which process
Only one writer of `members` exists: `publishMembership` in the same file, called by cargo preparation (`🛠️preparation/🟦️.ts`, any `repo cargo`, test or `dependencies ensure` that prepares owners) and by `📜️script.ts members --write`. Nothing else (lock sync, closure, gate cache, manifest-gate) writes `members`.
Correlation: `repo dependencies ensure --language=en` restarts every 2 to 3 minutes (ready stage retry, all failing: 07:29, 07:31, 07:35, 07:38 to 07:40, 07:43, 07:50 to 07:53, 07:53:52 running). Drift 07:54:33 is 41 s into the run started 07:53:52 (pid 87346, still running then); the others fall inside runs of the same loop. No other `repo` run finished at 07:41:40 or 07:44:44.
NOT proven: which tree that run derives membership from. Candidates: (a) a captured or sealed implementation or snapshot that reads HEAD-era manifests and publishes into the live worktree; (b) a fleet peer (this machine is origin g1-m17 of 21) whose `dependencies ensure` or `sync --all` ran on HEAD manifests and whose newer Cargo.toml events win last-writer-wins over the older, unchanged crate manifests (explains why the crate manifests never revert, only the Cargo.toml pair). The replica daemon's store is at `/Volumes/semio-store/v1`; I started a search for Cargo.toml puts near 07:41:40 there but it did not finish.

## What I did
- No source change: the generator rule is right, so a fix without the writer's identity would be a guess.
- Started `workspace-member-drift-watch.sh` (ticket folder, background, 0.3 s poll). On the next rewrite it saves `ps`, both Cargo.toml files and the crate manifest line to `🗑️generated/claude-1214/drift/<HHMMSS>.*`. Stop it with `pkill -f workspace-member-drift-watch.sh` and delete `🗑️generated/claude-1214` when done.

## Recommended fix (needs the writer confirmed)
1. Make HEAD and worktree agree: the archivist commits the uncommitted `workspace =` ownership changes (kernel, pixels companion, out-of-space). Any HEAD-based snapshot or peer then derives the same membership.
2. If the next watcher capture shows the writer is a snapshot-based preparation, make it refuse (`concurrentEditV1`-style) to publish membership into a worktree whose crate manifests differ from the tree it read; add a test in `🗂️workspaces/🦀️cargo/🧪️tests/🪆️ownership/🟦️.ts` with a fixture where a crate flips framework to root between read and write.

## Update 08:05: the writer is inbound replication from peers (g1-m12, g1-m03), not a local process

Captures `🗑️generated/claude-1214/drift/075540`, `075833`, `075835`.

Ruled out:
- `repo dependencies ensure` (pid 91519, started 07:58:12, drift 07:58:33): its output log shows it still in the `source.served` phase and it later failed on the cache-image disk check; it never reached cargo preparation. It also fell back to stored generation cfd6d9f028dc, whose `🗂️workspaces/🦀️cargo/🟦️.ts` is byte-identical to the live file. Every stored generation since 2026-12-13 22:07 carries identical cargo code, so no process started after that (including the long-lived `repo mcp`, pid 463) runs a stale ownership rule.
- Sealed-snapshot pid 99157: it is `unit-cache fleet-upload`, unrelated.
- `mesh.mjs enrol` (pid 88641): the 07:55:40 rewrite was benign (kernel and pixels stayed in `exclude`; only the new `direct-tool-spawn` crate appeared).
- The generator itself: run in write mode against the live tree (with backup and immediate restore) it never puts kernel or the pixels companion in framework `members`.

Evidence for inbound replication:
- The drifted 075833 framework file lists kernel and the pixels companion in `members` AND in `exclude`. The generator keeps the two lists disjoint (ancestor-owned crates go to `exclude`, never `members`), so that state cannot be generator output. It is the union signature of a line merge.
- `.cache/f/lost/1797404312343-000000-g1-m12/🧰️framework/Cargo.toml` (07:58:32) is this machine's displaced local file: correct, kernel and pixels only in `exclude`. The disk at 07:58:33 equals that file plus exactly kernel and pixels in `members` plus one new crate. The replica log has `Applied 1 change(s)` at 06:58:33.152Z (07:58:33 local), then the guard fix at 07:58:35.
- Earlier displacements of the same pair sit in `lost/`: `1797403263559-...-g1-m03` (root `Cargo.toml`, 07:41:03), `1797403445205-...-g1-m12` (framework, 07:44:05), `1797403456364-...-g1-m12` (root, 07:44:16), `1797404013582-...-g1-m03` (root, 07:53:33), matching the 07:41:40, 07:44:44, 07:54:33 rewrites. Every displaced local copy is correct.

Mechanism: peers g1-m03 and g1-m12 still hold the HEAD-era crate manifests (kernel and pixels companion framework-owned; the root move is uncommitted here), so their own `repo` preparation writes `members` with those crates. Their `Cargo.toml` pair reaches this machine while our regenerated pair is unpublished. The replica's three-way line merge (`🔁️replica/🔀️merge`, `mergeLocal` in `🛬️materialise`) or the last-writer-wins install puts their added `members` lines on top of ours.

Not done, with reasons:
- No replica code change. The clean fix is in the replica apply rule: an inbound put whose `base` is older than the locally applied or unpublished content must not overwrite or merge into it for derived files, and the merge must not union `members`/`exclude`. That touches the TS and Rust twins of the apply path and its stale rule; it is not contained and I had no failing test in hand.
- The real cause to remove first: the peers' manifests. Get the three ownership edits (kernel, pixels companion, `out-of-space`) published or committed so peers derive root ownership; check `lost/` and peers `g1-m03`, `g1-m12` for the kernel manifest event. Until then the guard stays necessary.
- Contained follow-up if wanted: after any merge of a `Cargo.toml`, drop from `members` every entry also in `exclude` (the generator invariant), with a vector in `🔀️merge/🧬️schema` and its test; this repairs the union artifact but not a peer that replaces `members` outright.

## Update 08:30: fix implemented in the replica merge rule

Rule: after a replica three-way merge of a file named `Cargo.toml`, every entry of its multi-line `members` array that its `exclude` array also lists is dropped from `members` (the generator derives the two arrays disjoint; the exclusion is the owner's decision). Applied to the merge result in `mergeLocal`, in both twins.

Files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`):
- `🔀️merge/🟦️.ts`: new `reconcileWorkspaceMembershipV1`.
- `🔀️merge/🦀️.rs`: new `reconcile_workspace_membership` (byte-exact twin).
- `🛬️materialise/🟦️.ts` (`mergeLocal`) and `🛬️engine-follow/🦀️.rs` (`merge_local`): call it for `Cargo.toml`.
- `🔀️merge/🧬️schema/🔣️.json`: definitions `Reconciliation`, `Replay`, `MembershipFixture`.
- `🔀️merge/🧪️tests/🧫️fixtures/🧭️membership/🔣️.json`: four reconciliation vectors and one replay (base, ours, theirs, merged, reconciled) reproducing the 07:58:33 state: base has the crates only in `exclude`, the peer adds them to `members` keeping its own `exclude`, the local side adds a crate far away; the clean merge lists them in both, the reconciliation restores the local derivation.
- Tests: `🔀️merge/🧪️tests/🟦️.ts` (three new tests, schema check included) and `🛬️materialise/🧪️tests/🦀️.rs` (`the_workspace_membership_reconciles_like_the_typescript_twin`).

Verification:
- `bun test` of the real test file fails here before running anything: the `ajv` package is missing (dependency store absent). I ran the fixture assertions (reconciliations, replay, idempotence) in a scratchpad copy without ajv: pass. The schema-validation test is unrun.
- Rust: `repo cargo ... check` is refused (installed repo older than the checkout's Cargo contract, reinstall pending), so no `cargo check` ran. I compiled `reconcile_workspace_membership` standalone with the pinned nightly `rustc` against the same fixture: it passes. The `engine-follow` and `materialise` edits are unchecked by the compiler.
- Applied to the real 07:58:33 file the rule drops kernel and the pixels companion, and also `pixels/🎞️codecs` and `WindowFrame`, which were in both lists too.

Limits and follow-up for the fleet owners:
- The rule repairs the merge union only. A peer's whole-file put that is installed without a merge (no applied base, or a stale peer winning) is not reconciled, and the peers keep deriving the old ownership until their manifests agree.
- Bigger fix: refuse to merge or overwrite with an inbound put whose base is older than the locally applied or unpublished content for derived files such as workspace `Cargo.toml` (the apply path already has `STALE_BASE_POLICY_V1` and `baseGuardVerdictV1`; extend them to cover this case), and publish the three ownership edits so peers stop regenerating the old membership.
- Watcher stopped; `🗑️generated/claude-1214` (captures, probes, logs) and the watcher script deleted.
