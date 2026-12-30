# Audit feed chronology

Trace renders recorded events in time order and follows the newest. The same RFC 3339 parser compares timestamps across offsets for the newest-first audit query. The feed borrows records for sorting instead of cloning audit payloads. React and WGPU distinguish an omitted timestamp from the Unix epoch. An invalid timestamp stays visible as localized diagnostic detail with the original input.

An isolated Rust compile of the production parser passed 11 vectors and their feed order under `20261226T215328057Z-34991-spxn0j`. Luxon and SQLite independently reproduced the neutral fixture under `20261226T215147770Z-95407-t9rvoo`. Rust formatting parsed the shared renderer and Architect files. The actual React, WGPU and mounted Architect test cases remain unverified. The feed still materializes all events for a render.
