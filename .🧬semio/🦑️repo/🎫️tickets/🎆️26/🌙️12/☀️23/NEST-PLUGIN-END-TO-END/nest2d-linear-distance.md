# Keyboard pinning of waiting linear copies

The selected linear copy inspector now exposes its pinned centre distance along the target in millimetres, including when no solver placement is published. Entering a value uses change-rules, checks the selected current copy, validates the complete plan (segment bounds, bends and pin overlap), and emits the existing guarded ChangeLinear operation. A pinned copy keeps an Unpin action even when its solver row is absent; the inspector shows its authored distance while waiting. English and German labels distinguish an explicit distance from pinning the displayed position.

The language-neutral fixture and Rust unit test cover a waiting copy, unchanged peer pin, guarded expected plan, invalid limits/overlap/non-finite input, and unpin. Native crate, mounted inspector, and live solver tests were not run because another native build owns the shared lane.

An independent JavaScript interval calculation accepted the fixture distance and rejected its invalid values; it did not execute the Rust mutation or UI.
