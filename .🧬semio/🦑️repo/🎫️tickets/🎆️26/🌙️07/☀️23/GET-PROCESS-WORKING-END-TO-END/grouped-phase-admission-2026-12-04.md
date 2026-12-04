# Grouped browser phase admission

The post-light outer checkpoint now verifies publication source and bundle digests, the expected Process and Robotic identities, the optional five-component receipt, and the complete local activation and installation. It does not fetch preview assets. The admitted heavy command still begins with full served-byte verification and retains its existing checks throughout and after its work; the outer final served-byte check also remains. The activation verifier accepts `--verify-local` on the same verification path as `--verify`, excluding only the served-byte loop, and does not install or rewrite anything in this mode. The renderer proof manifest export is unchanged.

Test-first: `test-grouped-phase.py` initially failed against the old transition. It now passes three tests covering shared JSON transition cases, actual shell custody dispatch, altered identities, failed activation, and preservation of the full inner checks. No browser or heavy run was started. The cases use a stubbed grant and activation command; they do not prove an actual preview or publication is available.


The coordinator independently reran the three phase tests and the grouped guard tests. With the V10 preview stopped, the real `--verify-local` invocation against the exact V10 source and installed activation exited zero and printed `Process activation verified`. This confirms the transition check can validate that installation without a listening preview. V11 has not yet reached heavy admission.
