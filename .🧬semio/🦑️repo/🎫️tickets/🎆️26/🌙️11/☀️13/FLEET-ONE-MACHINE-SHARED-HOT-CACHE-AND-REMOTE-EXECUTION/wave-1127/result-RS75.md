ready to land (queued, precheck OK on the private copy; chain/tsc/test proofs NOT run, see end): GVF1c FS2e SP1b GI1k LB1e BS1d IN1d GT1d H448a12 WM1b FX12b SC1c WD1d FQ1a2 HR1d SR2k TR1a2. Stages under /Users/ueli/semio-wave-sp/1206/RS75/<id>.

# RS75 (12/06): gates/land/store group
- GVF1b -> GVF1c: hand-merged onto live typed verdicts (`named` added next to `verdict/cause/liveRed`, notice of all split lines, schema `named`). Queue front.
- GI1j -> GI1k (after GVF1c, HOLD-RS69 dead owner removed): frozen-tree `tree` threaded through baseline/typecheck (adapted to landBaselineAgainV1/attempt), 6 files dropped (live has scan, image tests, recheck). Queue front.
- LB1d -> LB1e (after GI1k): `infrastructure` status + `cause` merged next to live `refusal/causes`. Queue front.
- BS1c -> BS1d (after LB1e,GVF1c,SI1g): reused/inputs added on live verdict rows, blame merge. Queue front.
- IN1c -> IN1d (after BS1d,LC1c): `inconclusive` reason added beside live `baseline`. Queue front. Batch tree byte-identical to IN1c.
- GT1c -> GT1d (after IN1d): `too-large` removed from reason unions, text key, schema; `open` no longer tests too-large. Queue front.
- TR1a -> TR1a2 (after IN1d,GT1d): schema rebased on the new stack (was conflict:schema), 5 files.
- FS2d -> FS2e (after FS2a,GVF1c,CS1b,N5f), SP1a -> SP1b (after FS2a,FS2e): clean merges; FS2a/FO1e kept as TR1 requeued them (my FS2ab/FO1f dropped).
- HR1c -> HR1d (after FO1e): clean.
- SR2j -> SR2k: store opening rebuilt on live's mode-aware opener; requireCurrentRepositoryCacheStoreV1 and source-revision capture removed. LR2b/RT1g after rewritten.
- H448a11 -> H448a12 (after OV1b,H445A0q; HOLD-PV3 removed): owners gate, tests link; the old `mounts` change is gone because live dropped mounts. WM1 -> WM1b (after H448a12,ST1; HOLD-PV3 removed): clean.
- FX12a -> FX12b (after MM2a3,MM2b3): artifact test file dropped (live table physical-headroom.json already covers grant-fit).
- SC1b -> SC1c (after N2g,G1o,A1m; HOLD-RS70 removed): schema `absent`. WD1c -> WD1d (after A1m,G1o,WD1a): schema `stalled`.
- FQ1a -> FQ1a2 (FQ1b exists): replica + client hand-merged.
- Dependents' `after` rewritten in the same write (CB1b, CB2b, HR2ab, HR2b2i, WD2a-d, FQ1b, FQ2a-c, RM1k, RT1g, TY2g, N5f, PN1d, H469c, H388f1c, H388f3b, M1b, FV2b3-free).

## Open
- FQ1b (not mine) prints conflict:client on FQ1a2 and also conflicts on offload with N6c; restage needed by its owner (FQ lane).
- Proofs not run: load 80-90, proof slots full, my chain run on the old queue refused at LT2c (door/json conflict, not mine). Land gates prove the stack; cargo for SP1b/FS2 status.rs unproven.
- Scratch kept until landed: /Users/ueli/semio-wave-sp/1206/RS75.
