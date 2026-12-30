# 🧱️ Turn 15: what the round applies and tests

Written 23 Dec by a45311. Nothing here was compiled after the rebase.

## Apply, in this order

Precondition: turn 5 and `ports/sync-chain/{00,10,20}` are in the tree. Further sync patches were not there yet when this was checked.

1. `patch -p1 -E < $T/ports/nfc/neutral-crate.patch` (rebased on turn 5 + 00, 10, 20; applies there with fuzz 0)
2. `python3 $T/ports/returns/wire.py --apply` (checked after step 1: 9 files, every anchor holds)
3. `patch -p1 < $T/ports/clock-identity/9-clock-identity.patch`
4. `sh $T/one-at-a-time.sh python3 $T/ports/drop-statutes/go.py --apply`, then `python3 $T/ports/drop-statutes/rust.py --apply`
5. `CARGO_NET_OFFLINE=true cargo update --workspace --offline`, then `--locked --offline` exits 0. New packages: `semio-framework-normalize`, `semio-framework-repo-returns`; no external version may change.

`go.py` and `rust.py` were not rerun on the sync chain (no sync patch names a statute, language or GraphQL path, by text search): run both with `--check` first.

## Environment

One Rust build at a time, never below 13.5 GiB free (`ntc.sh` does not watch the floor itself). `ntc.sh` builds the live tree with the shared build folder and inherits `HOME`, so give it a scratch one:

```sh
S=/private/tmp/claude-501/s/021920679700/scratchpad; mkdir -p $S/turn15-home $S/turn15-capacity
export RUSTUP_HOME=$HOME/.rustup HOME=$S/turn15-home SEMIO_HOST_CAPACITY_DIRECTORY=$S/turn15-capacity
JOBS=2 sh $S/ntc.sh turn15-<group> <crates>
```

A name without `=` gets the prefix `semio-framework-`.

## Crates, smallest first

| Group | Crates (`ntc.sh` arguments) | Why |
|---|---|---|
| 1 | `normalize repo-languages repo-statutes repo-move repo-tree repo-codebase repo-graphql-fs repo-outcome repo-dashboard-repo-domain repo-cli-verbs repo-cli-tree-source-and-search repo-claim-command` | leaves; drop-statutes, claims |
| 2 | `filesystem-file-claims watch-policy repo-discovery repo-preflight repo-fleet-status-reader-workers` | users of the new crate |
| 3 | `replica-boundary replica-walk replica-book replica-engine-follow` | users of the new crate |
| 4 | `replica-git repo-returns repo-commit repo-preflight-command replica-engine` | returns wiring; the git crate |
| 5 | `repo-dashboard-plane-read repo-dashboard-console-gateway repo-dashboard-console-web repo-dashboard-terminal` | `Event::parse` and `normalize` of file-claims return `Option` now |
| 6 | `repo-cli` | root hygiene; biggest |
| 7 | `=semio-plugin-reactor-context =semio-renderer-wgpu-host-base =semio-renderer-wgpu` | clock identity, never compiled; browser-worker is web code, so a native test does not cover it |

Group 6: the test build of `repo-cli` needed more than 1.2 GiB of build folder. Without room: `check --lib --tests` through `gateway-native.sh`, then `"=semio-framework-repo-cli --test native-startup"`.

Expected red: `micro_commit_diff_prints_a_bounded_digest` in `repo-commit` (before this turn: the oracle stages its own `contributor.json`).

`repo-outcome`: more findings than the list means repair the lines; the list never grows.

## Without Rust, each through `one-at-a-time.sh`

- `🧰️framework/🔨️modules/🔡️normalize`: `📜️script.ts --check`, `🧪️tests/🟦️.ts`, `🧪️tests/🐍️.py`
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims`: `🧪️tests/🐍️.py`, `🧪️tests/🟦️.ts` (the TypeScript one did not load in the scratch skeleton, so it is unchecked)
- `M/🤝️shared-worktree/🚧️boundary/🧪️tests/{🟦️.ts,🐍️.py}`
- `M/🤝️shared-worktree/↩️returns/🧪️tests`: the Python oracle

## Forbidden

- Every test of `semio-framework-replica-daemon`: not part of this turn. It is allowed only in a tree with `sync-chain/00-test-isolation.patch` after that patch's own tests are green (`red-tests.md`, "replica-daemon tests are locked").
- Chaos, sweep and replica scenarios, and any test that runs git without an explicit repository of its own (`agent-rules.md`, "No test touches the real repository").
- Anything that starts a sidecar, warden, daemon, `repo` or a collector with the real `HOME`; never a real `repo cache gc`. The TypeScript candidates are listed in `red-tests.md`, "Tests that can start …": do not run one before it is checked.
- `repo dashboard`, and anything that downloads (`CARGO_NET_OFFLINE=true`).
