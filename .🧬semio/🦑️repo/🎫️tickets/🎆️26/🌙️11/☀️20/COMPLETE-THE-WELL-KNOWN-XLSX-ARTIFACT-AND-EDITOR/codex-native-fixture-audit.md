# Native Fixture Allocation Audit

The native gate log's `OriginalJobFixtureCaller::retire_step` assertion compares the retirement receipt to observed physical allocations, not two clock values. The binary used by the gate emitted `[DEBUG] close_source clock` within that observation. Current source no longer contains that marker.

The old `base_io_laws` executable was rerun for `controlled_import_tests::small_inputs_keep_the_synchronous_owner_and_large_inputs_get_the_controlled_one`: captured output failed with `(0,0)` versus `(91,0)` and `--nocapture` failed with `(0,0)` versus `(64,0)`. Running all controlled import tests with `--test-threads=1 --nocapture` gave 10 passes and one failure: only the first test failed with `(64,0)`, while six formerly failing tests passed after output initialization. This strongly implicates the compiled debug output rather than the fixture receipt logic; a clean rebuild is required to verify the current source.

All recorded failures in base IO, grid picks, base library, canonical save, strict and transitional libraries report the same source-close assertion and debug output. Some media-in failures show larger observed allocations alongside other trace output, so the clean rebuild must establish whether they have any additional failures. No fixture or product source was changed.
