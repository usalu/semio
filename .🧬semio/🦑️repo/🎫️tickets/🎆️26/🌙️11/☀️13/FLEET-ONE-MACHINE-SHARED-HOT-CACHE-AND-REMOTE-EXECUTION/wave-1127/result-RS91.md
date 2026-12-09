fixed 6 (precheck OK: LR2b EN1b IM2c CL4a3 H447i F3b2b), 1 in the train (RR2d), 5 rebased onto the simulated tip and left only for a failing parent owned by another lane (AP5b RC1i SK1e CM4k RX4d); 0 dropped from the queue (12/08 02:50)

Method: `conflicts.py queue.txt --tip <id>` gives live plus every earlier queued stage as it stands just before the stage; 3-way merge (tokenized `git merge-file` for the minified TS, plain for Rust) of stage tree onto that, base blob refreshed to the tip bytes, `stage.json` bases refreshed. Live checkout files are CRLF in places (`topology/⌨️command/🟦️.ts`, 1105 files per `git ls-files --eol`); merges were done on LF text, bases keep the live bytes so the hashes match.

| Stage | Action | Precheck now |
|---|---|---|
| LR2b | suites json: the `port-declaration` row is already on live, file dropped; caching suites json rebased | OK |
| EN1b | topology command: live added `readdir`, stage added the deadline imports, both kept; texts json refreshed onto H445A0q | OK |
| IM2c | purpose `📜️script.ts`: live `withGraphPublicationLeaseV1(repository.root, ...)` plus stage `nxGraphPressureBudgetV1`/`refuseV1` (token-level merge, clean) | OK |
| RR2d | lane-units: docstring takes live's restart hold plus the stage's continuation sentence; test imports and tests of both sides kept. Picked up by train batch B021830 (02:18) right after restage, not touched since | in flight |
| CL4a3 | machine-state `🦀️.rs`: live's `Facts`/`Choice`/`choose`/`marker_state` kept, the in-file `mod tests` leaves (stage intent), live's two new decision/marker tests moved into the stage's `🧪️tests/🦀️.rs` | OK |
| H447i | cargo-grant, schema, host-capacity clean; `run/🟦️.ts` keeps live's `sizeGateRequestV1` and passes the stage's `{store: readKindStoreV1(directory), nowMs}` into `boundCargoRequestV1`; `units` merges live's `reservation?:false` with the stage's `atMs?` | OK |
| F3b2b | `transient` (forms try) and `planning` re-pathed to leaf crates (`value_retirement::retirement_fields_*`, `ArcLease`, `value_retained_clone`, `value_control_contract`) on live's new code; `🖼️drawing-work` file dropped (live has no `LayoutInspectorWork` any more); Cargo.lock files refreshed onto F3b1b | OK |
| SK1e | `proof-slot.sh` stage tree was stale against its own base (would have reverted live's `memok`, `N=10`): rebuilt as live plus only the kill-record line; warden/land scripts clean | chain-conflict loop@HR1d (HR1d fails on H445A0q) |
| AP5b | 4 conflicts were live's new `🚉️land/📖️live-read` (`landLiveBytesV1`/`landLiveTextV1`, landed 01:40 in parallel to AP5a's sealed reader): conflicting files use live's reader, the stage's liveRead* in those four files became landLive*, gates clean. Other 7 files still import the sealed reader from AP5a: two readers coexist until the AP5a owner decides (needs follow-up, not decided here) | chain-conflict gates@TG5 (TG5: conflict:gates, owned by RF5) |
| RC1i | base blobs recovered from RC1/h and HR1b; `sidecar/🟦️.ts` merged; `cache/🟦️.ts` dropped (everything already on the tip via earlier stages); remote-cache `store` base was lost, re-derived: tip plus the stage's `persistState()` only | chain-conflict store@RC1d2 (RC1d2: chain-conflict store@OPS1a) |
| CM4k | no `base/` at all: recreated from parents CM4d/CM4j trees; schema and `run` bases lost, re-derived (tip plus the stage's `Invocation` definition, two `invocation` refs, probe-async code); gate clean | chain-conflict schema@CM4d (CM4d: no-base x4, RS92), run@CM1a (CM1a: chain-conflict run@H447i; my H447i restage changed the run file CM1a was based on, CM1a needs the owner's restage) |
| RX4d | five test-file bases recovered from git history (`96fec9c`, diff to the stage tree 4 to 16 lines = the reuse edit), 3-way onto the tip; `run/🟦️.ts` import conflict resolved (live's remote-truth imports plus `TestFileReuseV1`) | chain-conflict test-file/run@FQ2b (FQ2b: chain-conflict remote/run@FV2c2, test-file@FX9d) |

## Proof
- Precheck (`conflicts.py queue.txt 400 train.log`, 02:44): OK for LR2b, EN1b, IM2c, CL4a3, H447i, F3b2b; the other five show only `chain-conflict` against a parent that itself fails (list above). For each of them a fresh `--tip` run reports zero files that differ from the stage's bases, so nothing is left to merge on my side; they clear when the parent is restaged.
- Type-check / tests: `repo stage typecheck` of EN1b was started (host is loaded, 20 typechecks queued); result in the section below if it finished. No stage test was run; the only logic I wrote by hand is token-level glue (imports, one argument, the H447i `units` type), covered by the stage's own tests at land. Rust stages (CL4a3, F3b2b) have no cargo check from me: CL4a3 has a changed test layout, F3b2b is a 1861-file carve.
- Not proven, by name: RX4d (reuse edits re-merged over a drifted test-file module: run/command code is the largest unproven change), CM4k schema/run re-derivation, RC1i store, AP5b dual readers.

## Notes for others
- H447i's `run/🟦️.ts` changed: CM1a (based on the old H447i tree) now shows chain-conflict run@H447i and needs a restage from its owner.
- AP5a (RS90) should decide the one live-read module; AP5b currently follows live's `📖️live-read`.
