# Plugin Decl App Split (2026-12-14)

Problem: `semio-plugin-decl-app` breached source admission (30 files, 323,508 bytes vs 32 / 262,144).

## Result (source-pressure.py, tests included)
| Crate | Files | Bytes | Lines |
|---|---|---|---|
| semio-plugin-decl-app (core) | 21 | 195,069 | 2,591 |
| semio-plugin-decl-original-read (new) | 7 | 75,290 | 1,367 |
| semio-plugin-original-job-ownership (grown) | 12 | 71,077 | 655 |
| semio-plugin-decl-tool-records (new) | 5 | 26,121 | 499 |
| semio-plugin-decl-reserved-work (new) | 1 | 9,314 | 52 |
| semio-plugin-decl-media-export-retirement (new) | 1 | 7,041 | 58 |
| semio-plugin-decl-viewer-actions (new) | 1 | 3,746 | 57 |

All are at least 25% under every cap (196,608 / 24 / 3,000). The core margin is thin (1.5 KB).

## Why not a pure split
`ArtifactApp` (71 KB trait) and the A-generic job types (`ArtifactToolCompletion<A>`, owned job context, request structs, factory registry) depend on each other, so they stay together in core. A-free pieces were peeled off downward, pure consumers upward.

## What moved
- original-read: `DocumentOriginalRead{Session,Wake,Admission,Authority}`, `DocumentOriginalPagedRead` (`for_tool` now takes a bool instead of the registration).
- ownership crate: op-binary command, `MediaConstruction`, media-original-read. The two A-bound fns stay in core.
- tool-records: `ToolOwnerWitness` (now `of<A: 'static>`), reserved outcomes, bounded faults, raw input, `OriginalAuthoringEffect`, `completion_fault`, tool registration/publication records, natural source contract.
- reserved-work: `ArtifactReservedWork`, `ArtifactReservedRequestJob`, `admit_reserved_work`.
- viewer-actions, media-export-retirement: A-free / upper pieces.
Sources stay at their paths; crates use `[lib] path` and `#[path]`. 77 dependents were rewritten by script, about 60 Cargo.toml files got path deps, the `semio-plugin` facade mounts re-export the new crates. Roots, framework excludes and `📋️build-owners.json` are updated; membership audit reports 0 / 0.

## Verification
- `check -p` for tool-records, original-read, original-job-ownership, viewer-actions, decl-app: passed (exit 0) after one fix (`ArtifactToolRegistration` import in `🛬️lifted/🧬️context`).
- Direct dependents (reserved-work, media-export-retirement, decl-surface, job, command, instance-*, retained-command, composition, reactor, semio-plugin facade): NOT verified. First attempt failed in `semio-plugin-result-page` on a stale `NativeRetirementDecodeControl` import left from the earlier value-decoding split; fixed in `📃️pending/🦀️.rs`. The later attempts were refused by the capacity ledger (not enough free memory, exit 2).
- Layout workspace check: NOT verified, same memory refusal.

## Risks
- Source-text tests read moved files by path and may fail: tool-job-latest-wins raw-close `.ts`, builder-contract-part-7, natural-file-reserved-job-laws, surface-fixture.json, media turn `.ts`.
- The companion test crate (`🧩️app/🧪️tests/🥣️companion`) was rewritten by script but not compiled.
- semio MCP was unavailable, so no `ticket_open`/`ticket_close`.
