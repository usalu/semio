# 📈️ Progress Report (2026-12-04 04:00)

Follows [📈️progress-2026-12-03-evening.md](📈️progress-2026-12-03-evening.md).

## Progress

| Step | State |
| --- | --- |
| MCP server start | ✅ `initialize` answers in about 1 s |
| Graph read from a command snapshot | ✅ Build 28's graph read completed and planning reached compilation |
| Note component build | ⛔️ Build 28 fails to compile `semio-framework-value-native-owned`. That crate is under active edit by another agent, so the error is not ours. Build 29 starts automatically once `🌱️value` has had no edits for 10 min. |
| Catalog with `stdio-text` | ⏳ Generation 10 runs on the same graph read |
| Rust scheduler tests | ⏳ Rerun queued after the note build; the last run was blocked by the same `🌱️value` edits |
| Note actions, stdio, GIS, inference, full e2e flow | ⏳ After the note build and the catalog |

## Fixed since the evening report

All of these follow from commands now running from a frozen source snapshot instead of the live tree.

| Problem | Fix | Write-up |
| --- | --- | --- |
| A snapshot graph read restarted at publication because 37 live files had moved | Publication is keyed by the snapshot's graph digest, so the live-tree check and its restart path (exit 79) are gone | [🔎️graph-publication-stale-restart.md](🔎️graph-publication-stale-restart.md) |
| "Declared repository runtime entry required" on every test-file | The runtime entry is captured relative to the checkout the implementation was loaded from | [🔎️runtime-entry-snapshot-root.md](🔎️runtime-entry-snapshot-root.md) |
| `BUILD_MEMBERSHIP_CHANGED` killed builds 24 and 25 | Snapshot reads check their member list against the snapshot itself and drop missing members in the same pass | [🔎️membership-changed-fatal.md](🔎️membership-changed-fatal.md) |
| "Exact Original workspace required" in the resident service | The original checkout travels in the issued capabilities (`originalRoot`), not in `process.env` | [🔎️owned-workspace-snapshot-env.md](🔎️owned-workspace-snapshot-env.md) |
| "Live Original process issuance required": a second copy of the process module was loaded from the live tree | Provider paths are relative to the implementation root, so a split across checkouts cannot be written | [🔎️provider-paths-snapshot-root.md](🔎️provider-paths-snapshot-root.md) |
| `BUILD_OWNER_REGISTRY_INCONSISTENT` after 4 rounds in build 26 | Snapshot reads take the owner registry from the snapshot and never write the live one | [🔎️snapshot-lane-concurrent-readers.md](🔎️snapshot-lane-concurrent-readers.md) |
| "Cargo network grant belongs to another workspace", plus about 70 similar strict root comparisons | One shared law, `sameCheckoutRootsV1`, used at every site | [🔎️caller-root-equality-sweep.md](🔎️caller-root-equality-sweep.md) |

## Open

- `📥️native-caller.json` still forbids `originalRoot`, so a tool-less native caller started inside a snapshot is refused.
- These tests fail in code the agents did not touch: `📥️birth` (2 tests, parser source pacing) and the cargo `✍️writer` structure test (another agent's 82-line edit in flight).
- A lane lease could be lost if a client dies while the service still reads its lane. No sign of this has been seen.

## Expected finish

1. Note build 29, once `🌱️value` compiles: 1–2 h, since the graph memo is warm.
2. Note probe, then the stdio probe after catalog 10: 1–2 h.
3. GIS build and inference: 1–2 h.
4. Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) and wrap-up: 1 h.

Realistic estimate: **2026-12-04 midday**, provided the `🌱️value` crates compile again soon.

## Long-term proposals

1. **One checkout identity.** Every process carries `{root, original}` from its issuer. A path is compared through one law and never through string equality or `process.env`.
2. **Snapshot means snapshot everywhere.** Registry, membership, memo and change detection all come from the frozen cut, and the live tree is consulted only to decide what to publish.
3. **Keep broken shared crates off the build path.** A crate that does not compile should be detected before a multi-hour build starts, for example with a quick `cargo check` gate per affected crate.
4. **Priority lanes for capacity.** A long user-facing build should not wait behind agent test runs for the single graph slot.
