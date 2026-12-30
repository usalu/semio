# Stock CSV value lookup — 29 December

`StockValueCursor` is used by the paid stock CSV row writer. It previously compared an entire field name in one charged turn. It now compares at most one byte per turn, skips unequal byte lengths in constant time, and retains the original first-match behavior without allocating. The row and selected header must remain the same borrowed source across calls, as before.

The neutral fixture includes duplicate names, UTF-8, long shared prefixes, an empty name and missing names. A lodash and Node Buffer oracle passes all six cases; the Rust fixture law is authored but unrun because the native build lane is occupied. This fixes one charged lookup, not the other planner comparisons or the complete export.

A measured-row handoff cannot yet be mounted: the available compact-key cache cannot attest exact values, while funded definition provenance, evaluator preparation and completion owners remain incomplete. No export action or control was exposed.
