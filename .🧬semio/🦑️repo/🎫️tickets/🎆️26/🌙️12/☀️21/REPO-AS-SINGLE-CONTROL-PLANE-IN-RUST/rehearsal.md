# 🎭️ Rehearsal of the whole integration

On a scratch copy of the tree (taken at about 15:20 on 22 Dec, `patch`/scripts only, one process, **no compile, no tests**). Parsed after every step: changed JSON and TOML with a real parser, changed Rust with `rustfmt`. Driver and order: `rehearsal/rehearse.py`, `rehearsal/steps.json`.

Run it (Python ≥ 3.11): `python3 -I rehearsal/rehearse.py <base copy> <own work folder> rehearsal/steps.json [--until <turn>]`. The base copy holds `🧰️framework`, the root files, `CLAUDE.md`, `.devcontainer`, `.cargo`, `.config`, `.github`, `🧪️tests` and this ticket folder, without `node_modules`.

## Fifth run (chain extended to turn 20): 568 files changed, every changed file parses

Only what fails:

| Turn | Step | Where | Why | Adapts |
| --- | --- | --- | --- | --- |
| 7 | `command-speed/apply-reads.py` | preflight `⌨️command/🦀️.rs`, step "laws" | anchor predates the "names" step of turn 4 | ab58 |
| 18 | `cross-targets/peer-without-ureq.patch` | `Cargo.lock` 9527 | earlier turns changed the lock; all other hunks apply, and `network-framework.patch` applies after them | aff713 |
| 19 | `command-speed/apply-index.py` | `graphql` context core `Codebase::new(root), cancelled: None }`, `repo-cli` run-and-projection | anchors exist today; later turns added fields there | ab58 |
| 20 | `go-removal/step0.py` | `command-tree/🦀️.rs` `root_command("benchmark")` | turn 10 rewrote the command tree | Go removal owner |
| 20 | `go-removal/coordinator.py` | `http-route-contract/🦀️.rs` `differing: Vec<String>` | the anchor is not in the tree even before any turn | Go removal owner |

The go scripts import `patch.py` beside them, so they run with `python3 -B`, not `-I`. The deletion lists ran on the copy only. Turn 8, 9 and 15 collisions of earlier runs are fixed; turn 4 is adapted.

## Collisions

| # | Where | Earlier | Later, adapts | State |
| --- | --- | --- | --- | --- |
| 1 | `📸️checkout-snapshot/🟦️.ts` line 24 | a530 (turn 1) | aff713 (turn 4 chain) | **fixed** |
| 2 | `🩺️preflight/⌨️command/🦀️.rs`, step "laws" | aff713 (turn 4 names wiring) | ab58 (turn 7 apply-reads) | told, open |
| 3 | `⌨️cli/🚪️entrypoint/🦀️.rs`, cancellation line 8 instead of 7 | a4e16 (turn 5), aff713 (turn 4) | ad766 (turn 8) | **fixed** |
| 4 | `🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml`, dependency twice | ad766 (turn 8) | a751 (turn 9) | **fixed** |
| 5 | `Cargo.lock` 10673, preflight command `Cargo.toml` 19, `📖️texts/🔣️.json` 7, `🦀️.rs` 158 | aff713 (turn 4), ad766 (turn 8), others (lock) | a45311 (turn 15 returns) | **fixed** (now `returns/wire.py`) |

## Not covered
- No compile and no test: a chain that applies can still fail to build (a4e16 expects compile errors in new Rust already in the tree).
- Turn 3 has one hand edit (`run-direct` in `⚙️operations/🔣️catalog.json`) and turn 10 two TypeScript generators (`🗜️runtime/🟦️.ts`): not run here.
- Turn 12 `retire.py` belongs after a green round; here it ran straight after `wire.py`. Fixture regeneration (`SEMIO_WRITE_FIXTURES=1`) was not run.
- Turn 14 includes `leftover-uploaders.patch` (goes in earlier, after two runs); `exit-75.patch` and the pool patch are left out.
- In no turn: `cross-targets/*`, `snapshot-identity`, `-profile`, `-workers`, `damaged-snapshot`, `private-key-guard`, `replica-safe-copy`, `read-without-image`, `remote-cache-*`, `fleet-facts`, `preflight`, `incoming-merge`, `partial-batch/history-never-received.patch`, the loose patches at the ticket root. Many no longer apply; their authors have to say whether they are done or still wanted.
- Side finding for ab58: `apply.py` and its siblings loop for ever when no `CLAUDE.md` is found above them.

## 🧱️ Twelfth run: fresh base from the live tree, with Cargo workspace checks

- **Checks** after every turn that writes a `Cargo.toml` or `Cargo.lock`: `cargo update --workspace --locked --offline`, `cargo metadata --no-deps --offline`, every `path =` and `package.workspace` against real files. Both work on the untouched copy for the root workspace. `🧰️framework/Cargo.toml` cannot be resolved offline with the scratch cargo home (`parry3d` is not stored), so only `metadata --no-deps` and the path check cover it.
- **Base copy:** `complete-base.py` adds the files the root manifests reach outside `🧰️framework`.
- **Marked done** (`"done": true`, in the live tree): 0a, 1b, 1, 1d, turn 14 `cache-gc/leftover-uploaders.patch`, turn 16 watermark.
- **Steps added:** turn 9 `admin-commands/stage/apply-ports.sh` before `wiring-4-planning.patch` (it creates the `compile-health/🔌️ports` package that the member line names); turn 11 `dashboard-views/claims.py`; turn 14 `cache-gc/closure-content/port.py` (checked with `--check` on the end state, not yet run in the chain).
- **Result:** every step run applies, except the two now marked done. All manifests load and all paths resolve from turn 9 on.
- **Open:** `Cargo.lock` lacks the new crates and edges from turn 9 on (turns 9, 10, 11, 17), so `--locked` fails. `cargo update --workspace --offline` on the end state adds the 10 path crates, downloads nothing, and leaves the root workspace with no finding.

## 🔁️ Thirteenth run: turns 5, 6, 7 on today's tree, turn 2 behind turn 7

- Turn 4 is in the tree (`names-check/wiring.patch` reverses file by file, except `authored-progress.test.ts`, edited since); marked done.
- Turns 5, 6, 7 apply. Turn 2's eight patches apply on top of them. 138 changed Rust, JSON and TOML files parse; the root workspace has no Cargo finding.
- The runner was ended by SIGTERM (exit 143, sender unknown) after turn 7; turn 2 was applied by hand on the same copy, in step order.
