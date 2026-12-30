# Layout Wasm unit ceilings

The release run recorded 2493 MB for semio_hub_layout and 2437 MB for semio_s_artifact_layout_layout_mutations on wasm32-wasip2. The Warden explicitly cancelled the former above the 1536 MB library ceiling; the latter also ended by SIGTERM in the same pass. Added exact target-specific carving entries at 2742 MB and 2680 MB, respectively, each below ten percent over the observed peak. Other units and host protection are unchanged.

The focused SQLite-oracle test passed ten assertions after failing before the declarations. The existing ceiling suite passed 15 tests and 1834 assertions including its independent Python oracle and budget laws. No release build was started; a fresh scheduler/source capture is needed to pick up the policy.
