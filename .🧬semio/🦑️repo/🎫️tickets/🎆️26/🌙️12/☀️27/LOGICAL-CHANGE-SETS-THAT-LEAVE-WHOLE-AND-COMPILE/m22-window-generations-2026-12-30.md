# g1-m22: one change across six of my areas ("window input generations"), 30 December, 11:40

Found by lean-builds' type check of `m22-work-packs-stage`: it removes `readVecWindowConfigPackEntry` and `writeVecWindowConfigPackEntry`, which live's `🧾️app-channel/🎞️frame-codec/🟦️.ts` still uses.

- **What m22 did** (29 December, 14:30 to 19:32): when a window's settings are captured, the exact input generations travel with them. This changes the bytes of the frame `WindowConfigs`, in TypeScript and in Rust.
- **43 files name it,** found by the words `input_generations`, `CapturedWindowConfig`, `WindowInputGeneration`, `window-input-generations` in the saved texts: areas plugin, spr, forms, renderer, packs, rest, and 11 that no area holds, among them `🎞️frame-codec/🟦️.ts` itself.
- **Two of them conflict with live:** `📡️spr/🦀️.rs` and `📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts`.
- **Live has none of it.**
- **Therefore:** it lands as one set with a Rust compile, or not at all. A part of it would make one side write bytes the other cannot read, and the type check only sees the TypeScript half of that. `m22-work-packs-stage` and `m22-work-rest-stage` must not land alone.
- **Lesson:** my areas follow folders, not changes. Before any area lands, its new and removed names must be looked up in the saved texts of the same machine.
