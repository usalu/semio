# Search result register navigation

The active Search panel rendered each result as an entity pick but exposed no route to its owning register. A result from stakeholders, for example, could be selected while the visible Register window remained on Spaces. Results with a register ID in the existing REGISTER_IDS catalog now offer the same localized Show register tree-row action used by Checks, with an explicit registerId argument. Entity picking and the windowed result count remain unchanged. Unknown IDs are not offered an action.

Neutral cases reuse the existing Hall search scenario and cover a different register, elements, traces, and an unknown register in English and German. The independent SQLite and AJV oracle passed 1 test / 5 assertions. A native UI-tree projection test checks action, argument, locale and selection granularity but was not run; no Cargo or release build was started.
