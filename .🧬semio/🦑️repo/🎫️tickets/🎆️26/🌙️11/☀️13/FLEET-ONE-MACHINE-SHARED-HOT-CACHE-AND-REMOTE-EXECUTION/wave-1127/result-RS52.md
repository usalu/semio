# RS52 result (12/05)

Stage dirs: /Users/ueli/semio-wave-sp/1205/RS52/<id>. All four queue lines (and BS1b successors) are edited in place; TY2e, FV2b2, BS1b, FX9b carry HOLD-RS52 until their proof finishes.

- TY2e (was TY2d): 3-way merged onto live; 6 TY1f-held paths rebased onto TY1f tree files, 11 files identical to live dropped, store add/add given base entries; no TC1k dependency (typecheck files byte-identical to TY1f). Typecheck and 9 test files PENDING (proof slots full); chain-conflict at flow@GI1g depends on RS51 fixing GI1g.
- BS1b (was BS1) + IN1b + GT1b: gates base = GVF1b tree, rust gate base = SI1e tree; texts/schema/batch re-derived as merge(tb0, A, M) with base = M. Precheck will show conflict/chain-conflict (schema, batch) until LB1b and GVF1b land, by design. GT1b: chain strict pass and 52 tests passed before BS1b re-derivation; re-proof PENDING. GVF1b gates errors (width, refused) belong to FX18.
- FX9b (was FX9): test-file command re-applied on live (AffectedPortsV1 import + dynamic affected import in selectedRoutes); base = live blob. Typecheck hit the 600 s cap while waiting for capacity; rerun through proof slot PENDING, then startup law + test-file command tests.
- FV2b2 (was FV2b): policy and client hand-resolved, schema merged with FO1d tree, client base = FO1d tree, policy base = live. Typecheck/tests PENDING.

No live file touched. Forced/foreign files: GI1g, LB1b, GVF1b, N4b2 (owned by other lanes).

## 15:31 update
Proofs are blocked by host capacity, not by a red. FX9b typecheck holds a proof slot since 14:48; the overlay walk finished at ~15:02, then it has waited 1560 s for a 4096 MB exec grant (swap crowded, spare memory under the floor). FV2b2, GT1b re-proof and TY2e are queued behind it in scratchpad/rs52/serial.sh (log serial.log). No stage is proven green, so HOLD-RS52 stays on TY2e, FV2b2, BS1b, FX9b; overlays and scratch kept for the rerun. Owner of the next step: whoever has a free slot and memory, or RS52 resumed.
