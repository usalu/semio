# Native repo contract drift (capacity growth refused)

Date: 2026-12-10. Ticket: GIS-PLUGIN-END-TO-END.

## Symptom

Every capacity growth step ends with `Capacity growth / Kapazitätserweiterung: capacity contract changed` and
`native-capacity-growth-worker-exited {"terminal":"2"}`; a Hub cargo build stays at its 1,024 MB startup grant.

## Finding 1: how the native binary is built, selected, and why it is stale

- Build and install: `repo run repo-mcp:install` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📋️project.json`,
  target `install`, `dependsOn build`, `buildMode` fixed `release`). `build` runs `runBuildScript` (`…/🔌️mcp/🟦️.ts`), which for
  release calls `buildFrozenRepoReleaseV1` (`…/🔨️build/📦️release/🟦️.ts`): it captures a frozen source snapshot of the live tree,
  compiles `semio-framework-repo-cli` with Cargo and stages `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/{repo,release-source.json}`.
  `install` (`PublishingInstallScript` in `…/🔌️mcp/📜️script.ts`) publishes it as an immutable content-addressed generation
  `~/.local/share/semio/repo/g/<digest>/{repo,pair.json,release-source.json}` and flips `current.json` (`generation`, `mode`, `source`).
- Selection: `~/.local/bin/repo` is the stable launcher (the `dispatch-native.json` entry, 1.1.0, Dec 8 22:27). It dispatches to the
  generation named by `current.json` (`…/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`). Generations present: `4db5fedb…` (Dec 8
  22:27), `9e0aba63…` (Dec 8 23:23), `2e4ab05c…` (Dec 9 00:09, current).
- Generations are keyed by the release digest (source, lock, toolchain), not by the capacity contract. A binary is therefore
  rebuilt only when somebody runs the install; the Cargo ingress triggers a machine-wide single-flight install when it notices
  `the installed repo is older than the checkout's contract` (seen on `repo test-rust`).
- Why none since Dec 9 00:09: the install is the only path, it builds from the LIVE tree, and the live tree was never coherent
  for long. Failed attempts on record (`.cache/f/runs/*`):
  - 00:05 and 00:06 `repo run repo-mcp:install`: `TypeError … tiersSchema.definitions.EchoRevertPolicy.const` (a peer's shared-worktree
    `🎣️tiers/🟦️.ts` reads a schema definition not yet written).
  - 00:20 `repo tools`: `Closed repository cache partition declaration required (c39b1cac)` (peer raised
    `elastic.rust.maximumBytes` to 128 GiB while the schema caps it at 32 GiB). Fixed by the peer at 01:31.
  - 01:24 install (mine): same c39b1cac, plus `Cargo.lock … crate governor is not in the shared registry and this build has no network grant`
    (the lock is behind a manifest; offline, "stays as captured").
  - 01:32 install (mine): again the `EchoRevertPolicy` TypeError; still unresolved at 02:01 (schema 01:29 lacks the definition,
    the TS of 01:05 uses it).
  Each peer edit to a contract file, a TS reader or a manifest breaks the one build path until the peer completes the change.

## Why the check fires: the embedded contract is stale

The binary embeds the host-capacity schema (`include_str!`) and the policy. I extracted the embedded schema from generation
`2e4ab05c…` and compared the parts the schema lists in `x-contract` (annotations ignored) with the live schema:
parts `Protocol`, `Policy`, `Host`, `Request`, `Waiter`, `Grant`, `Reason` differ and a definition `Requester` is new.
The live tree changed after Dec 9 00:04 (the schema was committed at 22:49, then edited again until 01:05 Dec 10).
`checkout::of(root)` is then `None`, and `definitive_mismatch` is true. This is the designed refusal ("never silently accept").

Terminal `2` instead of the typed exit 78: generation `2e4ab05c…` was built before the `definitive_mismatch` branch
(`…/⌨️command/🏃️run/🦀️.rs`, `run_capacity_worker`) existed, so it ends on `host.ok_or("capacity contract changed")?` (exit 2). A current
build returns the typed exit 78 (`contractMismatchExit`), which the TS parent turns into the refusal `contract-mismatch`.

## Finding 2: which root `version::paired_root` resolves to inside a retained cut

`paired_root(start)` (`…/⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs`) walks the ancestors of `start_directory` (the `--repository` selector, else
`SEMIO_WORKSPACE_ROOT` / `REPO_ROOT`, else the current directory) and returns the first directory that holds a plain
`📋️project.json` and a `package.json` with `workspaces`. A cut under `~/.lv/o/3f08/c/<id>` carries both files
(checked on `4fa6c7e5eded` and `9f3ed308c7e2`), so with the cut as current directory (or as `SEMIO_WORKSPACE_ROOT`) the root is
THE CUT, not the origin. Therefore:

- The worker compares the schema/policy of the cut with the compiled contract. A cut stores the contract of its capture moment.
  Cut `4fa6c7e5eded` (captured 00:30) differed from the Dec 9 binary in `Protocol`, `Policy` (and more), and differs from the live tree of
  01:05 in `Protocol` and `Policy`.
- A binary built from the live tree mismatches every cut captured before the last contract edit, and a cut captured after
  matches nothing built earlier. The contract is a property of the checkout, so the binary has to be built from the checkout it serves.

## Design

Rejected: making the worker accept the contract of the issuing command or the sealed snapshot. The issuer is the same binary
(the worker is a re-exec), so a pinned value would trivially agree and the check would be void; the real question is whether
the TS layer of the checkout writes ledger rows in the format the binary reads. A pin would let a stale binary run against
`Request`/`Grant` shapes it does not know: silently accepting a mismatch.

Chosen direction (keeps the refusal, makes it actionable):
1. The refusal names the drifted contract parts, the root and the repair command, in both languages (implemented, below).
2. The binary generation is already content-addressed and several coexist; the missing piece is selection by contract
   (launcher picks the generation whose embedded contract equals the checkout's; absent: build from that checkout). That needs
   a contract digest in `pair.json`/`release-source.json` and a launcher change; it is staged as follow-up because it touches
   the signed launcher and the installation schema, and the live tree cannot currently complete an install.
3. For a cut build: capture the cut after the last contract edit and install from that same capture.

## Implemented (test first)

- `…/🌡️host-capacity/⌨️command/📜️contract/🧪️tests/🦀️.rs`: new test
  `a_mismatch_names_the_drifted_contract_parts_and_the_repair_in_both_languages` (drift lists exactly `Protocol` and `Grant`,
  ignores a reworded `Policy` description, empty for an equal schema; the notice carries both languages, the root and the repair).
- `…/⌨️command/📜️contract/🦀️.rs`: `drift`, `mismatch_notice`.
- `…/⌨️command/🏃️run/🦀️.rs`: `run_capacity_worker` prints `mismatch_notice(root)`; the exit code logic is unchanged
  (the TS source-shape test `growth-worker/🧪️tests/🟦️.test.ts` still matches).
- Not yet run: the Rust test and the install (see status).

## Status and commands

See the end of this file.

## Status (02:15): install BLOCKED by a peer's unfinished edit; nothing installed

Commands run (all `SEMIO_OFFLOAD=never ~/.local/bin/repo …`):
- `repo capacity status`: 7.8 GB available, 0 running, 34 live files differ from the sealed snapshot.
- `repo run repo-mcp:install` at 01:24: failed (`c39b1cac`, peer policy 128 GiB vs schema 32 GiB), also noted the offline
  `Cargo.lock` / `governor` message. Side effect: this run promoted the sealed snapshot automatically
  (`Promoting the live tree to a sealed snapshot`, 76a0bd6cb28d, 5be1e21a760f, cb2b5421c943 at 01:25:32) and its snapshot capture
  pruned the retained cut `4fa6c7e5eded` ("Snapshot 4fa6c7e5eded removed"); the only cut left is `9f3ed308c7e2` (captured 01:26,
  the broken-policy state). Recapture before any cut build.
- `repo test-rust semio-framework-repo-cli::a_mismatch_names_…` at 01:30: the Cargo ingress started the machine-wide install flight
  ("installed repo is older than the checkout's contract"); I cancelled it after 70 s with my command timeout.
- `repo run repo-mcp:install` at 01:32: failed with the `EchoRevertPolicy` TypeError. A waiting wrapper
  (`native-install-when-coherent.sh`, in this folder) polled until 02:15 for the peer to add `EchoRevertPolicy` to
  `🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json` (or drop `ECHO_REVERT_POLICY_V1` from `🎣️tiers/🟦️.ts`; `🎣️tiers/🦀️.rs` uses it as
  well); it never became coherent, so I stopped the wrapper. No generation was installed, `current.json` still names `2e4ab05c…`.

To finish once the tiers files agree (the live tree must be coherent for the whole run, about 2 to 4 minutes of capture plus the
release compile):
1. `sh .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/native-install-when-coherent.sh` (waits, then runs
   `repo run repo-mcp:install`; output to `🗑️generated/native-install3.out`), or run the install by hand.
2. `repo test-rust semio-framework-repo-cli::a_mismatch_names_the_drifted_contract_parts_and_the_repair_in_both_languages`.
3. Verify growth: `repo capacity run --memory=1024 -- repo cargo build` of a small crate that needs growth; the stderr of a mismatch
   now names the parts, and with a matching cut there is no `native-capacity-growth-worker-exited`.
4. For a cut build: recapture the cut after the install, because a cut carries its own contract.
