# Rust parts of the next `repo` binary (24 December 2026, about 06:55)

Read only. Nothing was built, checked or landed. Stages changed while this was read (`change-groups-engine`, `health-refused`, `health-record`, `native-holder-measure`, `replica-memory`), so compare the bases again before stacking.

Paths are short: `S/` = `~/.local/share/semio/`, `M/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/`, `HC/` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`, `FS/` = `M/📚️library/🏗️build/🚢️fleet-status/`, `SW/` = `M/🤝️shared-worktree/`. Package names are short for `semio-framework-…`.

"Live" says whether the stage's Rust files equal live. "Bases" compares the stage's recorded bases with live.

## Parts

| Part | Stage | Owner | Live | Bases | Compile and test |
|---|---|---|---|---|---|
| pack-check-resume | `S/pack-check-resume-stage` | worker recovery | no | match | compiles, 10/10 (queue note, 23 Dec) |
| why-not-ready-held | `S/why-not-ready-held-stage` | worker recovery | no | match | no Rust compile recorded |
| held-diagnosis | `S/held-diagnosis-stage` | worker recovery | no | match | TypeScript 15 pass; Rust not run |
| health-refused | `S/health-refused-stage` | fleet health | no | match | TypeScript quick check passed; Rust not recorded |
| (follow-on) health-record | `S/health-record-stage`, after health-refused | fleet health | no | match health-refused, not live | tests 9/9, quick check open; Rust not recorded |
| native grant measuring | `S/native-holder-measure-stage`, on top of `S/resident-charge-stage` | fleet health; handed to the landing session | no | match | rustfmt parse only |
| change groups, engine | `S/change-groups-engine-stage`, after history-paths-port | change groups session (the rollout table says health) | no | match live or the port | no Rust compiled or tested |
| `repo land status` | `S/land-status-stage` | slots | no | Rust matches; `land/🔣️.json` and `land/🧭️flow/🟦️.ts` moved, three-way merge is clean | no record found |
| `repo fleet agents` | **no Rust stage exists** | agent mesh | catalogue entry is live | n/a | n/a, see below |
| remote access, Rust twins | `S/remote-access-stage` | remote access | one file (`🧭️reach/🦀️.rs`) is identical on live, rest not | match | not compiled |
| receive-only-finding | `S/receive-only-finding-stage` | worker recovery | no | match | Rust twin not compiled |
| history-paths-port | `S/history-paths-port-stage` | worker recovery (ported from g1-m03) | no | Rust matches; `SW/🔁️replica/🟦️.ts` moved, merge is clean | compiles, **16 engine tests fail** |

## Rust files and packages

| Stage | Rust files | Packages | Other stages on the same Rust files |
|---|---|---|---|
| pack-check-resume | `SW/🔁️replica/🧷️packgate/🧾️objectsum/🦀️.rs`, `…/🧪️tests/🧬️freshened/🦀️.rs` | `replica-packgate`; `replica-tiers` (includes objectsum) | `held-new-files-fix-stage` (objectsum identical) |
| why-not-ready-held, held-diagnosis, receive-only | `FS/🩺️why-not-ready/🦀️.rs` | `repo-cli-fleet-command`, `repo-cli` | the three with each other |
| health-refused, health-record | `FS/📥️readers/🛡️memory/🦀️.rs`; `FS/🧮️aggregate/🔎️findings/🦀️.rs` | `repo-fleet-status-reader-workers`; `repo-fleet-status` | the two with each other |
| native-holder-measure | `HC/🎫️gate/🚪️selection/{🦀️.rs,learning.rs}`; `HC/🎫️gate/🫙️resident/{🦀️.rs,🧪️tests/🦀️.rs}` (new, included by selection); `HC/📏️decision/🎫️queue/🦀️.rs` | `capacity-run-admission`; `capacity-decision`; consumer `repo-capacity-command` | none found |
| change-groups-engine | `SW/🔁️replica/`: `⚙️engine/🦀️.rs` and tests, `🔄️engine-refresh/📮️publish`, `🛬️engine-follow` (main, `🔒️holds`, `🧳️sets`), `🧳️engine-sets`, `🏃️daemon` | `replica-engine`, `-engine-refresh`, `-engine-follow`, `-engine-sets`, `-daemon` | history-paths-port, `held-new-files-fix`, `change-groups-engine-check` |
| history-paths-port | `SW/🌿️git/{🦀️.rs,📚️committed,🧪️tests,🗂️history-paths}`, `🧪️tests/🛡️scoped-git/🦀️.rs`; `SW/🔁️replica/⚙️engine` and tests, `🔄️engine-refresh/📮️publish` | `replica-git`, `replica-engine`, `replica-engine-refresh` | change-groups-engine, `held-new-files-fix`, `history-paths-baseline-stage` (holds live copies, apparently the baseline run) |
| land-status | `M/📚️library/🏗️build/🚉️land/📋️status/🦀️.rs` and tests | `repo-land-status`; consumers `repo-land-status-command`, `repo-cli` | none |
| remote-access | `SW/🔁️replica/🧷️sidecars/🕸️mesh/{🦀️.rs,🧭️reach/🦀️.rs,🧭️reach/🧪️cause.rs}`; `FS/🕸️mesh/📥️reach/🦀️.rs` | `replica-sidecars` | none |

No listed stage carries a `Cargo.toml` or `Cargo.lock`.

## `repo fleet agents`
- The `agents` subcommand is already in `M/📚️library/🏗️build/⚙️operations/🔣️catalog.json` on live. `repo-cli` generates its closed command tables from that file at build time (`🗂️queries/🏭️catalogues`). From this reading, a rebuilt binary should accept it without any new Rust. Not tried.
- The design says `repo agents list` and the MCP tools and resource "need Rust and follow as a native stage". That stage does not exist.
- `agent-mesh-start`, `keyed`, `held`, `remote`, `receiver` and `notice` stages contain no Rust. The queue says keyed, start and held must not land.

## `repo land status`
The command already exists in Rust on live (`…/📋️status/⌨️command`). The stage only extends what it reports. The queue note from the disk session says the live command showed no lock while a landing was running.

## Conflicts
- **why-not-ready, three stages.** Order held → receive-only leaves 1 conflict (`🧪️cases.json`). held-diagnosis on top of those two leaves conflicts: `🦀️.rs` 2, `🟦️.ts` 3, `🧪️cases.json` 5, `🐍️.py` 1. It needs a hand merge. These are trial merges in memory.
- **change-groups-engine on history-paths-port.** `⚙️engine/🦀️.rs` does not have the port's text as its base, but merges cleanly. The other two shared files are based on the port.
- **`change-groups-engine-check` is stale** for `⚙️engine/🦀️.rs` and its test (held-audit rotation changed in the engine stage). Refresh it before using it.
- **`held-new-files-fix-stage`** should stay out: the recovery session was told to drop its own index in favour of the port. Its pack-check fix is the same objectsum file.

## Proposed chain
Each stage is taken `after` the one above. The blocked history-paths pair is last, so it does not hold up the rest.

1. `pack-check-resume`
2. `why-not-ready-held`
3. `receive-only-finding` (resolve `🧪️cases.json`)
4. `held-diagnosis` (rebase by hand)
5. `health-refused`
6. `health-record` (only if wanted in this binary; not on the list asked for)
7. `land-status`
8. `remote-access` (then `binary-rollout` and `mesh-host`, no Rust in them)
9. `resident-charge` (TypeScript), then `native-holder-measure`
10. `history-paths-port` (only after the 16 failures are explained)
11. `change-groups-engine`
12. optional: `replica-memory` (`replica-engine-persist`; already declares after the engine stage, merges cleanly)

**Landing is a different matter from the compile chain.** Rust and TypeScript stages never share a landing bundle (queue rule), yet most of these stages mix both. A compile-only stack is fine; how mixed stages get landed is not defined in the notes. `resident-charge` and `native-holder-measure` must both be landed with passing land checks **before** the rollout binary is built (coordinator).

## Cargo packages to check and test

Test (`repo stage cargo <stacked stage> -- test -p …`):

```
semio-framework-replica-packgate
semio-framework-replica-tiers
semio-framework-repo-cli-fleet-command
semio-framework-repo-fleet-status
semio-framework-repo-fleet-status-reader-workers
semio-framework-repo-land-status
semio-framework-replica-sidecars
semio-framework-capacity-decision
semio-framework-capacity-run-admission
semio-framework-replica-git
semio-framework-replica-engine
semio-framework-replica-engine-refresh
semio-framework-replica-engine-follow
semio-framework-replica-engine-sets
(optional) semio-framework-replica-engine-persist
```

Build, as consumers that end up in the binary (and test if time allows):

```
semio-framework-repo-cli
semio-framework-repo-land-status-command
semio-framework-repo-capacity-command
semio-framework-replica-daemon
```

This list comes from following `mod` and `#[path]` lines from each manifest, not from `cargo metadata`. It does not include every reverse dependency.

## Missing or unclear
- **Orphan Rust.** No manifest reaches `FS/🕸️mesh/📥️reach/🦀️.rs` (live and remote-access stage), so no `-p` compiles it. Nothing was found that includes `🌿️git/🧪️tests/🛡️scoped-git/🦀️.rs` in the port stage either.
- **history-paths baseline.** No result is recorded for the 16 failing engine tests on unchanged live.
- **Red tests on workers** (`red-crates-per-worker-2026-12-24.md`): `capacity-ledger` (`revise_waiter` missing) and `capacity-sampling` (`paged_swap_bytes` missing) test builds, after a deliberate revert. They sit next to the grant measuring work. A repair is in `S/fleet-native-2026-12-22/stage`, never compiled. Decide whether it goes first.
- **No green binary yet.** The hub's last self-reinstall (22 December) failed; the newest release receipt is the withdrawn `be2ef157`.
- **Other Rust waiting, not asked for:** `replica-history-index-stage` (`replica-engine-history`, waits for a build slot), `fleet-status-promotion-row-stage` (fleet-status render and summary; shares non-Rust fleet-status files with the health stages, clean merge), `g1m03-web-tui-stage` (large, changes the root `Cargo.toml` and the CLI) and `m14-manifest-stage` (manifests only). The last two were not checked against this chain beyond file overlap.
- **Owners** are taken from the notes; the stage files name only `agent` as the lane.
