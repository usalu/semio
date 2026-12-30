# Reconciled managed-gate successor

`nq` combines the 100-write, six-delete frozen `mw` tree with the exact two-file `np` reconciliation and the four `nn` postimages. Three `nn` files already matched `mw`; the Pages owner differs only by adding its `requiresWebGL2` type property. Its manifest SHA-256 is `19d8c05e45c8adeb2fa84d4d5dbc28494a6740373ac5f41f11730563e23230f0`. The guarded composer `nq-compose.ts` checked all source-stage manifest and tree inventories, every current live base or explicitly accepted postimage, and repeated source/live checks before publication. It refused unknown drift. Repo run `20261229T151401014Z-60181-ggbawg` created it with maximum path length 255.

The running preparation batch will change ten `nq` bases, so `nz-compose.ts` prepared `nz` with the same exact tree and deletions but the ten exact predicted `mm`/`nn` postimages as bases. It first required all `nq` bases to match current live bytes, required those ten postimages to match the `nq` tree, and rechecked source and live bytes during creation. `nz` manifest SHA-256 is `08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0`; tree inventory SHA-256 is `dc67e52f81bab1fc67cf2f76aeaa4c5afb4829f9e2ce5ed1ced6e9c6c0ee76f4`. Creation run `20261229T151644564Z-81893-2qajvx`; independent base-file and difference check `20261229T151738942Z-89392-3wud5s` verified 63 base entries, ten predicted transitions and six deletions.

`mp` and `r` remain distinct, ordered preparation-batch prerequisites. The `r` path would exceed 256 characters if copied into this ticket stage. `nq-gate.ts` requires the exact successful five-stage batch result, then verifies every `nz` base, the `mp`/`r` inventory and live and overlay bytes, the prior peer receipt, stage tree, and deletions before and after each managed test. Its test selection mirrors the existing combined `mw` checker. It does not replace the separately required Cargo, cancellation, editor, lock, normal landing or downstream browser gates.

While batch `20261229T150327867Z-74312-shonnq` was still running, `nq-gate.ts … --inspect` showed exactly the ten predicted changed bases and seven transport files (`20261229T151807039Z-93408-ant6gt`). The normal invocation refused the unfinished batch before creating an overlay or running tests (`20261229T151716415Z-86414-vii8k5`). No full managed gate, native build or apply was started. If the batch fails, applies different bytes, or any other base drifts, the gate must refuse; do not alter historical receipts or waive these checks.

After the exact batch succeeds and capacity is available, the prepared managed-test command is:

```sh
repo tools exec --light bun -- '<ticket>/nq-gate.ts' 20261229T150327867Z-74312-shonnq
```

The inspector is read-only and can be run with the same command plus `--inspect`. The full `nz` gate remains unrun and needs normal gate and end-to-end source-custody validation before a release or landing.
