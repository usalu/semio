not ready: SC1s1b and SC3s3c restaged and requeued, precheck OK; RT1e requeued but the precheck still prints 2 `chain-conflict:...@1203/RM1/stage` lines, which come from the in-flight RM1h itself (not from RT1e).

# RS44 (12/05)

- SC1s1 -> **SC1s1b** (`/Users/ueli/semio-wave-sp/1204/SC1/a`): the door 3-way conflict resolved (live's `attempt`/admission structure kept, `scope:()=>snapshotEditHealthScopeV1(...)` added inside it, import widened); the two tests files merged clean; all 5 bases are live bytes. Precheck OK. HOLD removed.
- SC3s3b -> **SC3s3c** (`.../SC3/s3`): door rebased onto SC1s1b's new tree (`source` plumbing dropped, `roots` kept, live admission kept) and then onto LT2b's door tree (coordinator ordering: no `doorPolicy.light` remains in SC3s3c; `buildDoorTakesLightV1` comes from LT2b); `after` is now `SC3s2,SC1s1b,LT2b`. Source tests file rebased: its chain base is now the SC1s2d tree. Precheck OK. HOLD removed.
- SC1s2c -> **SC1s2d** (`.../SC1/b`, not mine, not in flight): its `source/tests` file had to be re-based onto live (a peer changed an import line next to SC3s3's hunk; git cannot merge adjacent hunks). Afters of SC2s2 and SC2s3 renamed. Side finding: SC1s2d now prints `conflict:🧊️frozen` because a peer changed live `frozen/🟦️.ts` at 05:06; SC2s3, SC4s1 (`snapshot@SC3s2`) and SC5s2 are flagged downstream. Someone must restage SC1s2d's frozen file.
- RT1d -> **RT1e** (`.../1203/RT1/stage`): command-tree base recovered from git history (`c7d39e7de9`) and the other missing bases too; conflicts hand-resolved: entrypoint TS test (live's recursive head grammar plus `routes`), schema enum (`mcp`, `routes`), run-and-projection (`root_command().paths()`, base is the RM1h-on-live merge). Chain-base paths of RM1h rebased onto RM1h's tree. Precheck: only `chain-conflict:🚪️entrypoint@1203/RM1/stage` and `chain-conflict:🚀️entrypoint@1203/RM1/stage` remain: RM1h's own tree does not merge on live in `mcp/🚀️entrypoint` and `cli/🚪️entrypoint` (live added `workspace_server`/`serve_workspace`). RM1h is in flight (B023046); only its owner can fix it. RT1e has `after RM1h,SR2h`, so it does not start before RM1h ends. Rust unexecuted.
- Holds removed in one atomic queue write (plus the LT2b `after` in a second one).

## Proof (overlay `~/.l/3f08/boot-RS44`, nice 15, transpiler cache off, direct bun, `--timeout 120000`, pinned python)
- Overlay = live + SC1s1b. snapshot root tests + edit-health tests: 80 pass, 0 fail, 517 expects.
- Stage-restricted tsc on the 5 SC1s1b files: 0 errors in the 5 stage files (errors elsewhere are importers, pre-existing).
- SC3s3c and RT1e: not built in an overlay (no `repo stage chain` yet; Rust not compiled); proven only by precheck.
