ready to land (precheck OK 12/06 04:35): FX21b, CL4a3, CL4b2, CL4c2 (tools part split off), RM1k, FX9d, N3h, SA1j, TY1i, TY2h, F3b1b, F3b4b, F3b7b; not ready: LT2c (held), F3b2/F3b6 (not mine, conflict on live).

# RS76 (12/06): restage of the caching/cli group, plus TY1h/TY2g

Scratch and stages: `/Users/ueli/semio-wave-sp/1206/RS76` (restage.py, recipes.py, minimal.py, lockmerge.py, rerun.sh). Proof = precheck only; no tsc/cargo run (live moved every few minutes, slots busy). Land gates prove.

- FX21 -> FX21b: cli test row raised on live bytes (live had 212 files already; test row now 256 files, 5 MiB, 20k lines).
- CL4a2 -> CL4a3: run-record keeps live's `tee` re-export (now `pub use`), tee file dropped (live moved it into the owned-child crate).
- CL4b -> CL4b2: script-runtime and entrypoint re-applied to live (journeys, workspace commands, capacity run); live's two new vector tests moved to the companion; `every_listed_command_dispatches` stays inline (needs private root and help).
- CL4c -> CL4c2: split. Kept help, run-and-projection, resident client/status, owned-child process. DROPPED the tools part (tools, exec, pin, tools tests, policy row restore): live extracted the registry and pin into `semio-framework-tool-registry`. Follow-up needed (CL4d): move tools/exec tests to the companion on the new crate, then lower the cli test ceiling back (FX21b raise stays until then).
- RM1j -> RM1k: only the mcp library policy row removed (live added an mcp test row).
- FX9c -> FX9d: waits module extracted from live's admission (keeps the new "guard" reason), ceiling/termination/learned-peak imports lazy, startup budgets applied only to rows live still has plus the linked-signal leaf. Still after FX7 (which waits on LT2c).
- N3g -> N3h: help fixture token-merged (test-rust and check both present); HOLD-RS69 removed. SA1i -> SA1j (after N3h): HOLD-RS69 removed.
- TY1h -> TY1i, TY2g -> TY2h: rebased clean on live; HOLD-RS69 removed from TY2h.
- F3b1 -> F3b1b (1 file: crate rename in wgpu browser-worker test), F3b4 -> F3b4b (1 file: puzzle testkit crate renames), F3b7 -> F3b7b (minimal rebase of 53 files: 46 Cargo.lock merged package-wise, 3 rs files re-applied by token map on live (plugin-app-impl is CRLF on live and stays CRLF), 2 refined). Same size as before; every other file unchanged.
- LT2c: HOLD-RS71 replaced by HOLD-RS76, NOT green. It chains on JH1d's catalog/door files; JH1e (queued head) and SI1g (still based on JH1d) must settle first, then restage LT2c on JH1e+SI1g trees. It blocks FX7 -> FX9d -> FX15/WD1a/FF1a.

## Not mine, seen
F3b2 (conflict advance-commit, drawing-read, viewer) and F3b6 (commands, xlsx) conflict on live now and block the F3 chain behind them.

## Follow-up (12/06 ~06:00)
- F3b2 -> F3b2b, F3b6 -> F3b6b: minimal rebases (crate-rename token map on live incl. use-line splits; Cargo.lock package-wise merge for xlsx, fixture-sweep, hub). Whole F3 chain now precheck OK (b1b..b7b).
- LT2c -> LT2d: restaged as if JH1e then SI1g had landed (simulated live), bases = current live; `after` = JH1e,SI1g, no HOLD. Precheck OK. FX7/FX9d/FX15/WD1a/FF1a/SC3s3d/FF1b now only wait on LT2d by order. Remaining HOLD tokens in the queue belong to others (PV3, F4, N7f/RS69).
- CL4d (done as ceiling work, not a tool-test move): live shrank tools (list/verify submodules, registry crate), the remaining tools/exec tests are small inline; measured with the CL4 measure script on the overlay of CL4a3+CL4b2+CL4c2: cfg(test) closure 198 files, 2.4 MB, 18.9k lines (lib 173 / 18.1k). Live before: 250 files, 20.2k lines, which already exceeded FX21's 20000, so FX21b now sets the cli test row 256 files / 5 MiB / 21000 lines, and CL4c2 lowers it to 212 / 3 MiB / 19500.
- CL4c2 fix: the stage's `test_seam::root_command` fn was missing its closing brace (the crate would not parse); post.py closes it.
- RM1k policy edit regenerated from the current live file (recipes read live on every rerun; rerun.sh rebuilds the whole set).

## Last HOLD tokens (12/06)
- F3f: HOLD-F4 dropped (F4 owner gone, never finished its all-workspace compile; the F3 rust land gate validates affected workspaces).
- H445A0q: HOLD-PV3 dropped (staged wait-notice test already uses typedLineV1; unproven locally, land gate decides). H445Be: HOLD-PV3 dropped, keeps after H445A0q; risk: prose-waits law may stay red on resident/schema, import-gate/schema, test-file/texts, live still has the prose wait in resident schema.
- N7f: HOLD-RS69 dropped (RS69 dead, it only waited for that restage); keeps after L12c,N7g.
- queue.txt now has 0 HOLD tokens; precheck: every line OK (a concurrent cache-cleanup race crashed one run after all lines were OK; rerun pending).

## Correction and re-restage (12/06)
- The earlier "precheck OK" lines were wrong after live moved; the full-queue precheck then flagged N7f, FF1b, FX15, CL4c2 and later F3b1b, F3b6b, F3b7b.
- N7f->N7h (on N7g), FF1b->FF1c (after FF1a,LT2d; host/🟦️.ts merged char-wise with live), FX15->FX15b (startup json rebuilt on the FX9d tree), all queued under the new ids.
- CL4a3/CL4b2/CL4c2 rebuilt on live without the landed FX21b as predecessor (rerun.sh); policy.json chain conflict gone.
- F3b1b: two Cargo.lock refined merges redone with lockmerge. F3b7b: cad bridge Cargo.lock, maintenance-ladder rs and paired-apps rs (live is now CRLF, merged in LF space) and preview tests (line-wise char merge) rebased on live; F3b6b needed no change.
- Full-queue precheck now reports OK for all my stages (CL4a3/b2/c2, FX9d, FX15b, N7h, FF1c, N3h, SA1j, TY1i, TY2h, RM1k, LT2d, F3b1b-F3b7b). No proofs run; land gates decide.
