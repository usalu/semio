# Infiltration flow input precision

The mounted panel now assigns `flowPerExteriorAreaM3SM2` the mutation schema step `2.777777777777778e-05` SI; other fields retain 0.01. The existing `FlowPerArea` dimension continues to store m³/(s·m²) and shows cfm/ft² in IP. For SI 0.00018, its displayed values are 0.00018 SI and 0.03543307 IP; steps are 0.00002777777777777778 SI and 0.001 IP. Existing command conversion preserves the held SI value when the displayed IP text is unchanged. The projected native panel law checks both values, steps, unchanged bridge, and a nudge. It has not been run natively.

The neutral regression first failed against the predecessor (run 20270101T104123249Z-16684-t2qj9k), then passed with independent SQLite physical conversion and Rust tree-sitter syntax checks (3 tests, 11 assertions; run 20270101T104357029Z-19906-pin9b0). SQLite computes the conversion independently from the exact 0.3048-metre foot and 60 seconds per minute. This does not execute the Rust inspector or prove browser behavior.

Mounted source owners: `✏️editor/📌️panels/🔍️inspection/🦀️.rs` and its `🧪️tests/🔬️unit/🦀️.rs`. Live package admission: production 166665 bytes and 2426 active lines; tests 246690 bytes and 3722 active lines, below 262144 bytes and 4000 lines (run 20270101T104301768Z-18722-92szx7). Test source was subsequently adjusted only by correcting one decimal spelling; rerun when native capacity permits.

All infiltration methods currently show the same editable control list. The new wall-area method uses the same physical rate field as exterior-area infiltration and gets its own localized label; it does not require remapping to a different control. Other method-specific visibility is an existing broader design choice and remains unchanged.

Post-mount model slice: all 14 SHA-256 postimages matched (run 20270101T103837485Z-13132-v4s5bo); exact production claims were released as fixed. No duplicate native build was queued.
