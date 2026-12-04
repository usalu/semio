ready to land: all 8 stages resolved in place (N9b, F2k, F2b1, F2b2, F2b5, F2b6, F2b8, J1); queue lines unchanged, none dropped or obsolete

# RV4: hand-merge of queued stages onto live (12/04 ~01:45)

Scripts and scratch: /Users/ueli/semio-wave-sp/1203/RV4 (merge.py, lineapply.py, rw2.py, j/). No overlay boot, no cargo, live never edited. All stages re-scanned: zero base drift left at 01:44 (live peers keep editing; the land reports any later drift).

## Per stage
- N9b: resolved. Cargo.lock merged clean; drawing/editor Cargo.toml: the removed dev-dependency edge `semio-s-artifact-stdio-semio` re-checked unused (live added tests/ordinal and new deps after it), removal re-applied onto the live file.
- F2k: resolved. 14 manifests: peers moved the pinned crates onto the facade `semio-framework-value`; the stage intent (add `semio-framework-value-derive-root`) re-inserted next to the facade line. 
- F2b1: resolved. 5 .rs files (compiled-components, job-crossing, wgpu native-io source, xlsx diff, retained-relationship) re-derived by re-running the F2 rewrite machine (scripts/f2c.py `rw_file`) on the CURRENT live text; needed leaf deps verified present in the stage manifests. Some clean line merges applied via git merge-file first.
- F2b2, F2b5: resolved the same way (1 file each).
- F2b6: resolved (3 conflicting + 5 files that drifted meanwhile, re-derived).
- F2b8: resolved: 9 conflicting + files re-derived; 4 of them were CRLF on live since 12/03 23:43 (pack-value, receipt, call): rewritten on LF text and written back as CRLF to keep the peers' line endings. Also fixed a defect that was already in the stage: four manifests (kernel/ui, ui/contract/values, plugin/job, plugin/job/receiving) listed `semio-framework-value-native-owned` twice (path dep beside an existing `.workspace = true`), which tomllib and cargo reject; the added path line is dropped.
- J1 (TypeScript, 3 files): resolved by hand merge.
  - jobserver: peer changed reconcile to `<= expected` / `!== expected` and `tryAcquire` to refuse at `held >= tokens`; J1 sweep drains surplus (`found < expected` replaces the channel only on a deficit; surplus is drained, which subsumes the peer's `<=` probe). Peer tryAcquire guard kept.
  - job-slots / component-pass: peer added `CargoAttemptScopeV1` (`run(pass, slot, releaseScope)`, `scope` option); J1 adds `PassLaneV1`. Combined signature `run(pass, slot, releaseScope, lane)` so the landed peer test (tests/attempt) stays valid; J1's own lanes test updated to `(pass, slot, _release, lane)`. Both options (`scope`, `queue`) are passed from component-pass.
  - Risk: peer scope serialises passes of one target/build pair while J1 lanes give each concurrent pass its own target; the scope is still taken for every pass, so lanes only matter after the scope releases. J1's concurrency test may need the scope to be per lane (not changed here).

## Proof
- All 2134 stage Cargo.toml parse with Python 3.12 tomllib; J1 three .ts files parse (bun build --no-bundle). rustfmt was not enforced: the stage files are compact one-line style already unformatted at base; git merge-file results were checked pre-existing vs new (no new diffs).
- Not run: cargo, bun test, typecheck (memory rule).
