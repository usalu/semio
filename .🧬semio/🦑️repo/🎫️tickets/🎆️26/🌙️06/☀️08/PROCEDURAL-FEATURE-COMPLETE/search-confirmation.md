# Window search confirmation repair

Restored the missing native search navigation owner and the shared JSON fixture consumed by the React and native tests. Search now records an explicit choice against its draft, ranks tools using the shared engagement scorer, keeps command labels, and prevents closed-list Space from activating a command while allowing a chosen tool. The Rust fixture include resolves to the actual shared UI path; it did not need a path change.

The isolated Vitest spec in this ticket passed 9 cases against the real component and shared fixture, including a rendered Space/Enter interaction. Tree-sitter parsed the native navigation file with no errors. The full component suite could not collect because ownership.json is missing. The normal repo test-file route also refused its Vitest configuration with a transform error. Native type-checking is not yet verified; Rust formatter and scoped preflight were canceled after waiting over four minutes on capacity. The native command-name matcher lowercases Unicode but does not yet reproduce React’s full accent folding; native and React matching can differ for accented names.

The navigation fixture was recovered concurrently while peer copies were checked; two peers supplied identical SHA-256 `63cb66b99210775d3d427aa8d52c8f7409ead37588bd00eb4062e6caf261bbe3`, and the guarded write left the live file untouched. The three changed source paths are at most 159 Unicode scalar values and 227 UTF-8 bytes relative to the repository root.

## Editor ownership and navigation

Restored the independently authored ownership fixture. A keyboard event now resolves the window that owns its target, and a focus request resolves an explicit or focused active window without falling back into a peer. Chosen suggestions retain their identity across reordering, reset when the draft changes, and share their active row with the combobox and list. Alt+Arrow opens and closes suggestions; empty results remain visible as a status. Session transitions retire stale local drafts.

The full existing WindowSearch component suite plus one draft-reset regression passed 33/33 under light Vitest and jsdom. Repository typecheck failed to find a ready fleet worker and was canceled while waiting for a 7035 MB local reservation; it did not produce a typecheck result. Native Unicode accent-folding parity remains unverified and is not changed in this follow-up.
