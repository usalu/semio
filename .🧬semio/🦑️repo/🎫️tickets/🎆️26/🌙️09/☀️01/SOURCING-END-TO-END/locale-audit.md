# Sourcing locale audit

The pool module toggles are localized UI commands, not immutable plugin names. `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🏊️pool/🦀️.rs:123` renders their text with `catalog_module_label`. The catalog at `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🦀️.rs:548` specifies English/German pairs Beams/Balken, Windows/Fenster, Slabs/Decken.

`journey-kit.ts:28` incorrectly expects German `moduleSlabs: "Slabs"`; the expected toggle text is `"Decken"` (English remains `"Slabs"`). The current `journey-surfaces.ts:25` fixture already has all three correct pairs and uses module IDs for toggles. The `moduleSlabs` entry appears only in the locale dictionary, so this discrepancy alone does not establish a failing journey. No runtime execution was performed.
