# Authored number defaults and Try restoration

The inspector formerly presented numeric defaults as a normal number control, which sent rounded binary64 to the action bridge. A text-transporting numeric control now sends the original digits, and Rust and TypeScript question patching use the same answering parser to store signed or unsigned 64-bit values. Empty text clears the default; out-of-range integers are rejected. The shared vector covers 2^53+1, the signed and unsigned 64-bit limits, clearing and overflow.

Try's initial-answer path converts the intrinsic default to pack JSON values, persisted answer text is parsed by the lossless pack JSON codec, and the renderer's `shown_text` emits integer variants exactly. A Rust fixture now checks both initial and restored values in the generated numberText control; a renderer DOM test checks exact value after mount and remount. The Rust fixture was not executed locally due the recorded generated-source/capacity gate. This is not a full native Try navigation execution.

The Forms schema declares `min`, `max`, and `step` as binary64, and the inspector uses numeric transport for those fields. Integers not exactly representable in binary64, such as 9007199254740993, cannot be represented exactly as those bounds; this lane does not alter their contract or add a new validation UI.

The authoring regression failed before implementation (20261226T163909257Z-93231-q7m7ey). Afterward the combined answering, authoring, and sharing suite passed 36 tests (20261226T164032622Z-1549-1azu70), and the combined focused typecheck passed (20261226T164059849Z-4161-5dleik). Two renderer DOM tests passed (20261226T163827994Z-89347-h80boj).
