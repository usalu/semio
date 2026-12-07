# Live run restart scoping

## Problem
Long live commands (`repo capacity run -- repo ./📜️script.ts dev playground bim native prototype`) restarted from scratch when (a) the tool's own TypeScript changed ("Preparation implementation changed" then "Restarting with the current implementation") or (b) an unrelated input changed ("Input observation anchored at ... restarting with a fresh snapshot"). Six restarts end the command.

## Findings
- The pin exists and is already open in live mode: `withImplementationPinV1` in `🏗️build/📜️script.ts`, `⌨️command/🏃️invocation`, `⌨️command/🌐️host` (process wide), and every received script invocation (`withReceivedImplementationPinV1`). About 20 self-checks return early under it. No second mechanism was needed; the snapshot route's frozen tool copy (`tool.pinned`) is the stronger variant of the same promise.
- Hole (a): `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody` ignored the pin. `assertCargoPreparationInputCurrentV1` threw `staleImplementationV1` / flagged an implementation edit for every changed recipe source (`row.sources`), and `readCargoPreparationSourceEditV1` turned the child's flagged edit into `staleImplementationV1` in the parent. Both are what the log lines "Preparation implementation changed: <path>" and "Restarting with the current implementation (N of 6)" come from. (The remaining unguarded `staleImplementationV1` sites are the held-snapshot cut check, which is the snapshot route, exit-code propagation and refusals classification.)
- Hole (b): "Input observation anchored at <file>" is only the rendering of any concurrent edit that escapes every layer. The root `Cargo.toml` case comes from `withCargoWorkspaceSelectionV1` (snapshot layer, 5 attempts). Its `adopt` step already keeps the captured snapshot when the projection `[selected scope, profile, workspace.metadata]` is unchanged, but `selected` contained the complete `members`/`exclude`/`memberManifests` lists of the 1000-line root manifest, so every peer that added or removed any crate moved the projection and restarted the run. Source and lock edits are already scoped to the closure (units of the artifact plan, announced fresh units for the live origin, `projectCargoLockClosureV1`, resolver lock closure), so they stay strict.

## Design
1. Pin: in custody, a changed recipe source (`row.sources`) is left to the next invocation while `implementationPinnedV1()` holds. The observation still records the digests the run loaded, so the receipt names the loaded bytes and the next invocation's witness sees the difference and prepares again. Consumed inputs (`row.inputs`, outputs, directory rosters, resolutions) stay strict. A child that is not pinned and reports an implementation edit is retried in place by a pinned parent (`concurrentEditV1(..., "build")`, retried by the build layer) instead of restarting the tool. Unpinned behaviour is unchanged.
2. Scope: new `cargoWorkspaceClosureScopeV1(selected, directory)` in `🗂️workspaces/🦀️cargo/🟦️.ts` reduces the selected workspace in the projection to its owner, lock and `member` (do the member patterns still admit the built package and not exclude it). Members of other crates no longer move the projection. A selection whose manifest is the workspace owner itself (`.`) keeps the full list because it builds every member. Profiles and `workspace.metadata` stay in the projection, and a change of the built package's membership still retries on a new snapshot. Selection text (en/de) names "of the built package".

## Changed files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts` (pin honoured at the two implementation sites)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` (`cargoWorkspaceClosureScopeV1`, projection)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧬️schema/🎯️selection.json` (texts)
- Tests: `🛠️preparation/🧾️custody/🧪️tests/📌️pinned/{🟦️.ts,🔣️.json}` (new), `🧪️tests/stale-implementation.{test.ts,json}` (pinned port and rows), `🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/{🟦️.ts,🔣️.json}` (five member-scoping rows, manifest/files per row)

## Tests (light, `repo tools exec --light bun -- test ./<file>`)
- consumption `-t "workspace selection"`: 3 pass (new rows: unrelated member added, removed and reordered = continue; built member dropped, built member excluded, owner manifest with member added = retry).
- custody `📌️pinned` + `🔁️churn`: 5 pass (SQL oracle as second implementation, language-agnostic JSON fixtures).
- custody `🧪️tests/` directory: `stale-implementation` passes with the new pinned rows; `encoding/budget.test.ts` ("resolver phase respects the authored ceiling") fails identically on the untouched function (its text replacement misses the second `import.meta.url` occurrence): pre-existing, not touched.
- No cargo build or `dev playground` was run.

## Limits
- A run already in flight keeps its old code; the fix applies to the next invocation.
- `semio` source/lock edits inside the plan's units still restart by design (strict provenance).
