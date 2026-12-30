# 🧩 Patches that belong to no turn

Checked on 22 Dec at 15:50 against the live tree, hunk by hunk, with `hunk-state.py` (in = the state after the patch is there; lines in = all added lines are there, the surroundings differ; before = not applied; changed since = neither state is found, needs reading). The full output is at the end.

| Patch | Result | Owner |
| --- | --- | --- |
| snapshot-identity/changes | **missing** (all hunks before, two new files absent) | a4e16fe1ef0c7720d, with turn 5 |
| snapshot-workers/changes | **missing**, one hunk | a4e16fe1ef0c7720d, with turn 5 |
| incoming-merge | **missing**, 41 of 43 hunks | a3eb3d2cd73e5406e judges with the stale base; sync stays off |
| older-version-wins | **partly missing**, 4 before, 9 to read | a3eb3d2cd73e5406e |
| remote-cache-evidence | 7 to read | a6d49a041d2556a1f |
| task-view-cargo-isolation | **missing**, one hunk (test) | a6d49a041d2556a1f |
| self-update-pin | **missing**, two hunks in the os product | a6d49a041d2556a1f checks whether it is still wanted |
| damaged-snapshot, private-key-guard, replica-safe-copy, read-without-image, snapshot-profile, history-never-received, promoter-memory, the capacity-grant and custody patches | in, up to 1 to 5 hunks that changed since | no turn; the changed hunks are read by the owners of the area |
| all others | in | done |

```text
ports/snapshot-identity/changes.patch {'before': 22, 'no file': 2}
    📚️library/🏗️build/📸️snapshot/🟦️.ts {'before': 5}
    📸️snapshot/📋️inventory/🍎️macos/🦀️.rs {'before': 3}
    🏗️build/📸️snapshot/🪟️copy/batch.rs {'before': 2}
    🔨️modules/📁️filesystem/📝️workspace/🦀️.rs {'before': 1}
    🏗️build/📸️snapshot/📋️inventory/🦀️.rs {'before': 1}
    🏗️build/📸️snapshot/📋️inventory/🔣️.json {'before': 1}
ports/damaged-snapshot/damaged-snapshot.patch {'changed since': 3, 'lines in': 2, 'in': 7}
    🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts {'changed since': 2}
    🏗️build/📸️checkout-snapshot/📖️texts/🔣️.json {'changed since': 1}
ports/private-key-guard/guard.patch {'in': 24, 'changed since': 3, 'lines in': 3}
    🤝️shared-worktree/📒️journal/🛢️blob/🦀️.rs {'changed since': 1}
    🤝️shared-worktree/🔁️replica/🧪️tests/🔑️private-key.ts {'changed since': 1}
    🔁️replica/⚙️engine/🧪️tests/🦀️.rs {'changed since': 1}
ports/replica-safe-copy/safe-copy.patch {'in': 37, 'lines in': 2, 'changed since': 1}
    🗃️lost-layout/🧪️tests/🧫️fixtures/🛟️safe-copy.json {'changed since': 1}
ports/read-without-image/all.patch {'in': 21, 'changed since': 1}
    📚️library/🏗️build/🗂️queries/🦀️.rs {'changed since': 1}
ports/remote-cache-evidence/changes.patch {'lines in': 2, 'in': 4, 'changed since': 7}
    🏗️build/🌐️remote-cache/📊️status/🦀️.rs {'changed since': 2}
    🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs {'changed since': 1}
    🧾️evidence/📦️packages/🦀️rust/Cargo.toml {'changed since': 1}
    🏗️build/🌐️remote-cache/🧾️evidence/🦀️.rs {'changed since': 1}
    🌐️remote-cache/🧾️evidence/🧪️tests/🟦️.ts {'changed since': 1}
    🚢️fleet-status/📥️readers/🌍️fleet/🦀️.rs {'changed since': 1}
ports/remote-cache-status/changes.patch {'lines in': 2, 'in': 37}
ports/fleet-facts/changes.patch {'lines in': 1, 'in': 6}
ports/preflight/changes.patch {'in': 1, 'lines in': 1}
ports/incoming-merge/incoming-merge.patch {'before': 41, 'in': 1, 'changed since': 1}
    🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts {'before': 14}
    📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts {'changed since': 1, 'before': 5}
    🛰️sidecar/🚦️ready/🧬️schema/🔣️.json {'before': 6}
    Cargo.lock {'before': 5}
    🏛️sealed/🚦️trampoline/🧲️group/🟦️.ts {'before': 3}
    🔨️modules/🏃️process/🔒️leases/🟦️.ts {'before': 3}
ports/snapshot-profile/changes.patch {'in': 5, 'lines in': 2, 'changed since': 1}
    🏗️build/📸️snapshot/⏩️advance/🟦️.ts {'changed since': 1}
ports/snapshot-workers/changes.patch {'before': 1}
    🏗️build/📸️snapshot/📋️inventory/🔣️.json {'before': 1}
ports/partial-batch/history-never-received.patch {'in': 2, 'lines in': 1, 'changed since': 1}
    🔁️replica/⚙️engine/🧪️tests/🦀️.rs {'changed since': 1}
promoter-memory.patch {'in': 15, 'lines in': 3, 'changed since': 1}
    🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts {'changed since': 1}
native-caller-tests-declare-their-birth.patch {'lines in': 2, 'in': 1}
fleet-status-read-only.patch {'in': 10}
cargo-metadata-failure-is-named.patch {'in': 6}
capacity-grant-format-11-after-safe-raise.patch {'in': 6, 'changed since': 2}
    🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json {'changed since': 1}
    🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json {'changed since': 1}
release-tests-follow-the-code.patch {'in': 10}
store-trim.patch {'in': 7, 'lines in': 1}
profile-detail-holds-the-planning-aggregate.patch {'in': 1}
machine-path-never-moves.patch {'in': 15, 'lines in': 1}
native-build-and-orchestration-tests-follow-the-code.patch {'in': 5}
retained-release-guard-restored.patch {'in': 4}
self-update-pin.patch {'before': 2}
    🏭️operation/📦️packages/🦀️rust/Cargo.toml {'before': 1}
    🚪️open/🏭️operation/🫴️record/🦀️.rs {'before': 1}
older-version-wins.patch {'in': 15, 'before': 4, 'lines in': 1, 'changed since': 9}
    🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts {'changed since': 3}
    🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs {'changed since': 2}
    🔁️replica/🛬️engine-follow/🧳️sets/🦀️.rs {'before': 2}
    🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts {'before': 1}
    🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json {'before': 1}
    🤝️shared-worktree/🎣️tiers/🧪️tests/🟦️.ts {'changed since': 1}
native-caller-tests-follow-moved-code.patch {'in': 5}
cancel-signal-disposition.patch {'in': 4}
doctor-oracle-second-implementation.patch {'in': 2}
gateway-native-signals.patch {'in': 1}
copy-freshness-callers-are-tested.patch {'in': 3}
capacity-grant-format-safe-raise.patch {'in': 19, 'lines in': 4, 'changed since': 5}
    💻️client/🔌️mcp/📥️installation/🟦️.ts {'changed since': 2}
    🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts {'changed since': 1}
    🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json {'changed since': 1}
    🔌️mcp/🔨️build/📦️release/🟦️.ts {'changed since': 1}
capacity-custody-reasons.patch {'in': 13}
capacity-custody-owner-identity.patch {'in': 26, 'lines in': 1, 'changed since': 2}
    🎫️gate/🚪️selection/🧪️tests/stress.rs {'changed since': 1}
    🌡️host-capacity/🧪️tests/🪤️foreign-row/🟦️.ts {'changed since': 1}
task-view-cargo-isolation.patch {'before': 1}
    🏞️task-view/🧪️tests/🦀️cargo/🟦️.ts {'before': 1}
host-schema-ajv-strict.patch {'in': 1}
```
