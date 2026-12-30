# 2D copy-state history targets

The missing 2D batch arm borrows each change's part ID and reports the full batch length, matching the existing 3D history target and other part-level conflict segments. The mutation leaf's separate target API keeps its full copy-key labels. This handles an empty batch, multiple entries, repeated part IDs and UTF-8 bytes without collapsing entries.

The language-agnostic fixture `history-copy-target.json` and SQLite checker verified four ordered batch expectations; the checker also extracts the actual Rust target arm, length arm and byte reader into a generated focused probe. The generated Rust probe was not compiled or run: even the requested light Rust compiler execution queued a managed reservation and was cancelled. A source audit found all 27 2D enum variants covered by the target match and explicit lengths for all seven plural mutation cases.

The separate `KINDS` roster omitted `move-stock-anchor`. It now matches, in exact order, all 27 Rust enum variants, the JSON schema union and TypeScript union. The existing `kinds_spell_every_variant` Rust test covers the schema-to-roster relationship; it was not run here.
