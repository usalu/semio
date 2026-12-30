# Isolated native 2D linear gesture verification

`nest2d-held-native.py` reads the existing language-neutral `linear-group.json` fixture, compiles the actual extracted `linear_key`, `linear_drag`, `linear_drag_leaf`, `validate_linear`, validation primitives and `ChangeLinear::successor` functions, and runs them as native Rust. A separate SQLite query validates the fixture's touching intervals and expected shifted positions. The harness passed through `repo tools exec --light python`, with an explicit local Python path.

The actual helper produces distances `[6, 8]` for the fixture's `[1, 3]` group shifted by 5. A gap of 0.5 rejects that pair because the two length-2 segments touch; SQLite independently agrees. A genuinely spaced pair `[1, 4]` rebases to `[6, 9]` while preserving gap 0.5. Changes to the selected source element or curve reject, an unrelated added element is preserved, and an invalid target position rejects. The actual successor retains unrelated non-linear fields and rejects a later linear-plan race.

The original dispatch regression had incorrectly expected a valid gap-0.5 rebase of the touching pair. The owner changed that test to start with gap 1, so it selects `[1, 4]` before reducing gap to 0.5.

This isolated harness supplies local stand-in structs and a token-to-snapshot decoder; its snapshot validation wrapper validates the linear plan only. It does not test the actual JSON decoder, full crate compilation, held-tool transaction lifecycle, dispatch-to-solver integration or mounted UI. The warnings in its native build concern visibility of harness stand-in types, not production Rust.
