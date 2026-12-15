# 🔎 GIS inference_run wire reserve refusal and double cancel (flow-e2e-fast #6, #11)

## A. `guest Core wire reserve exceeds its actual work` (#6)

Not a source defect. `check_core_wire_grant` (`plugin/host/wake/policy/operation/guest/rs`) is right: a Semantic StepJob crossing (header 184) needs 3286 work and 93 items, and the flow granted `workUnits` 100000, `maximumItems` 100000. The ledger shows 87 431 of 100 000 items and 99 902 of 100 000 work already spent on the Semantic account when the next crossing was admitted (available work=98): binding the 31 KB gismap into the request body costs about 3 work and 3 items per byte, so the flow budget was simply too small. The reserve is correctly refused instead of the guest being started with a fuel it cannot answer within.

Evidence: `flow-wire-reserve.jsonl` (`generated/c31-wire-reserve.txt`): workUnits 100 000 reproduces the exact refusal (16 s); workUnits 100 000 000 with items 4 M and 500 MB axes passes the reserve check and reaches the guest.

Fix: flows `flow-e2e-fast.jsonl` and `flow-e2e.jsonl` use workUnits 100 000 000, maximumElapsed 120 000 ms and the 4 M items / 500 MB retained policy on `inference_run` and `inference_submit`. No source change, so nothing to rebuild.

Next blocker (guest side, not touched): with a funded budget `inference_run` answers PRECONDITION_FAILED `inference refused: original inference service is not registered` (`inference/gateway/rs:193`, lookup `artifact_inference_service` in the guest process-global registry). The gis component does not register `s.gis.gismap.inference` in its own guest registry (gis `inference/rs` exposes `inference_service()`, registration happens through `register_artifact_inference_services` during plugin assembly). Needs a gis component fix and rebuild (the user's step).

## B. Second `inference_cancel` answered ok (#11)

Server is right, flow was wrong. `JobRegistry::request_cancel` (`mcp/ui/job-registry`) answers PRECONDITION_FAILED only for a TERMINAL job (documented, covered by `cancelling_an_unknown_or_already_terminal_job_is_a_typed_error_not_a_silent_no_op`). A running guest job with `cancelRequested` is still non-terminal until the guest observes the cancel, so a repeated cancel is an idempotent ok (second `cancel-requested` event).

Fix: the `inference_events` call before the second cancel now polls (`attempts 30`, `interval 2`, `until "state": "cancelled"`) so the second cancel hits a terminal job.

Open: in the verified run (`generated/c32-e2e-fast.txt`) the submitted job stayed `running`, `activation: opening-guest`, for over 60 s after its cancel; it never reached `cancelled`. This is the guest instance open/retirement stall after #6 failed (the other agent's poll refusal / instance retirement area), so #11 still fails until that is fixed.
