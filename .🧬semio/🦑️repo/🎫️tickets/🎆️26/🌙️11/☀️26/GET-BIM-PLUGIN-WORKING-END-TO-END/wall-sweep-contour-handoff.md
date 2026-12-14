# First Wall Sweep Contour Handoff

The requested private contour/profile/solid delta was not implemented. No candidate manifest or solid receipt exists. Do not treat the proposed `IfcWallSweepSolid::committed_id` as an available API. No live source was changed.

The exact inspected base inventory SHA-256 is `62fb354ab17d17252804a4ca0ca458c281e7e35477e8063f22a6d6f762b4a4b5`. Its staged IFC root and source-backed fixture have SHA-256 `0df19ac55a8192dcb4c24320246866cc7a635c324ac1fea9d03929e0745f0c10`; the staged writer/wall-sweep-origin file has SHA-256 `b49a2b7b1a17b05d5cffb6ef0832475b85eb60c37f68a7cd81a6b139be9226e0`. These are inventory entries; no fresh tree-wide preimage inspection was run.

The retained section vectors specify contour #1727 with ordered references [468, 1724, 1725, 1726, 468], profile #1728 and extrusion #1729 of depth 0.315. The fixture in the staged IFC root reaches these corners and retires the corner receipt immediately after replay. Extend it before retirement to cover denied grants, incremental progress, exact IDs, replay, altered contour rejection and retirement.

The writer exposes `receive_closed_polyline_step`, `verify_closed_polyline_receipt_step` and `receive_polyline_profile_step`. The latter accepts an IFCPOLYLINE; `receive_closed_profile_step` requires a composite curve. These APIs require paid incremental donor preparation and a source-bound frontier to prevent accepting unrelated or reordered points. The existing `FrameCurveDraft` in first-door-curve shows one paid reference or allocation per turn; the voided profile draft illustrates the corresponding funded donor lifecycle. The profile must use the arbitrary closed profile without voids. The position-aware extrusion still needs its own bound receipt and validation; the slab extrusion receiver hardcodes an identity position. The caller must retain and authenticate the same graph nonce, basis, corner order, axis and length across turns and perform controlled retirement.

The current corner code verifies an individual point using decimal parsing after publication; the owned scan publication replay may provide a bounded same-graph alternative, subject to checking its precise replay semantics and retained charges. Neither this change nor the extrusion interface was implemented.

No compiler, source fixture, or historical oracle was run during this investigation. Historical capture evidence does not establish new Rust output.
