# Checks mixed register hints

A finding group is keyed by entity ID. Previously its lookup discarded unhinted findings when taking register hints: if a saved group contained one finding hinted to traces and another unhinted finding for the same ID, the presence of the same ID in both traces and elements was hidden by a traces-only scan, so the stale group exposed a false selection and Show register action. An unhinted finding cannot disambiguate that collision.

The mounted lookup records whether any grouped finding is unhinted. Such groups scan all registers and navigate only when the ID is globally unique and any explicit hint agrees; groups with only matching hints retain the scoped scan. Conflicting hints and duplicate rows remain non-actionable. The existing actual Rust projection law now reads neutral cases covering both mixed hint orders, a unique mixed group and a unique row inconsistent with the hint.

The updated independent SQLite/Ajv oracle and focused source-wiring check were red before the source fix (20261228T170657446Z-47072-q6jh9t), and the combined existing/new checks pass four tests, 30 assertions (20261228T170728268Z-48461-fu7pc6). The actual Rust projection law has not been compiled or run; no frozen capture or native build was changed.

The exact production entry_places source also executed against all 11 neutral cases and four scan-scope assertions with an isolated Rust register port (20261228T171211650Z-60235-4wr2gz). Full mounted native projection remains outstanding. The Architect Bun subtree passed 99 tests and 2,015 assertions in 20261228T171226761Z-60962-y4rhxe.
