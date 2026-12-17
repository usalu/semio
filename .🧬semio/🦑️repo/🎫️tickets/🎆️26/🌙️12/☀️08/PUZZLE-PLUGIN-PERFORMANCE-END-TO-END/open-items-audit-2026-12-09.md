# 🧾 Open Items Audit 2026-12-09

Read-only reconciliation of `hot-path-audit.md` (1–15, R1–R14), `budget-inventory.md`, `prior-performance-findings.md` and all `*-report.md` files.

## Audit items

| Item | Status | Residual |
|---|---|---|
| 1, R1–R4, 13 (2D board projection, scenes, entity index) | DONE (s2d) | first derivation per root O(doc); `glyph_catalogs_json` String copy per pane |
| 2–7, 10, 14, 15 (3D brush, fill, vortex index, mesh set) | DONE (s3d-brush, s3d-fill) | `SceneConfig.kind_catalogs` not Arc |
| 8 (2D fill checkpoint) | PARTIAL | `JobTurn::Checkpoint { state: Vec<u8> }` still O(P) per checkpoint |
| 9 (2D force layout) | PARTIAL | changed handles decode per handle; handle count per command |
| 11 (5D shell offsets) | DONE | — |
| 12 (5D typed conversions) | DONE (main path) | kind-compat / catalog value hop per run start; scene document copy per build |
| R5 (cold apply sharing) | PARTIAL | `Arc::make_mut` in 2D `📸️snapshot` and 3D `apply_shared` deep-clones when shared (undo/history) |
| R6–R8, R12 (viewers) | DONE (s-viewer) | cache keyed by 64-bit fingerprint, no revision id in `Viewer::render` |
| R9 (3D windows) | DONE | — |
| R10 (5D windows) | PARTIAL | 5D selection serde round trip, `part_kind_field` |
| R11 (reach) | PARTIAL | 5D transform tests never reported run |
| R13 (TS compose-model) | OPEN | `find` per edge, `includes` per field |
| R14 (browser wasm bundle) | OPEN | single 92.9 MB bundle |

## Ranked open follow-ups (user-visible Puzzle impact)

1. Fund 2D publication (the red `original_node_emission…` law). Lanes retained2d-5/6 in progress.
2. Same unfunded kit preparation in 3D and 5D (`funded-kits-audit.md`).
3. R5 shared-Arc deep clone on apply.
4. Import ingress full-field `Vec<u8>`, 3D 145 KB import refusal, unbudgeted import timing (prior items 5, 6).
5. 5D `OriginalWorkScope` Drop panic on child emits (prior item 8), unverified, possible crash.
6. Per-node clone turn cost (~1250 turns/node); depth-255 needs iterative protocol (clonecost-2).
7. Browser wasm bundle split (R14).
8. 2D fill checkpoint O(P) (item 8).
9. 2D force-layout per-handle decode (item 9).
10. 5D selection serde and `part_kind_field` (R10).
11. 5D transform/window gates never reported (R11).
12. Viewer revision id instead of fingerprint.
13. 5D scene document copy per build.
14. 134 store units per 3D edit (s3d-ceremony candidates).
15. Missing budgets: 2D/5D viewers, 5D paste, React 5D render, time-travel replay, import timing, 3D viewer render.
16. Idle lease steps, pretty-JSON batching (unverified).
17. Canonical tree work-quote gap (`a_wide_window_seal_chains…`, 911 vs 256).
18. 2D `cold_ceiling` on candidate/inverse/source-custody owners.
19. Store test health: `durable_map_three_store_assembly_late_member_rejection…`; storeclone fixes now gated (21/22 retained lib).
20. 3D testkit counts only `Effect::LoadDocument`.
21. No Puzzle bench/SLO.
22. Infrastructure: scheduler reaper, repo-wide build-dir lock, 2D unit crate split, stale lockfiles.
