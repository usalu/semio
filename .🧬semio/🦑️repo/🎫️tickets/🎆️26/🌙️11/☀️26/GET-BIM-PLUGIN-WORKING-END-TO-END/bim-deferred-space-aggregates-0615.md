# BIM Deferred Space Aggregates

2026-12-13 06:15 UTC

The private receiver donor deferred-space-aggregates.rs authenticates the completed space inventory and 48-work deferred spatial frontier once at admission. Later turns retain source and graph scope, compare storey/space keys bytewise, count and then collect occurrences in original source order, reserve group capacity before pushing, and emit each nonempty storey relation at the exact graph tail. Its companion deferred-space-aggregate-row.rs constructs a dynamically sized IFCRELAGGREGATES donor without the five-child limit of the previous spatial row. Both retain their owned data for controlled retirement.

The retained IFC4 exports independently contain four source-ordered storey-space groups of lengths 1, 2, 5 and 4, relations #4120–4123. IfcOpenShell verified both captures and a changed-order control via bim-space-aggregates-oracle.py (run 20261213T061326144Z-32135-8enxxt). These are captured warm outputs; the staged receiver is not executed.

Donor SHA-256 values are b2c534362b4e4e730330bb5ed1357a15fbab0eaeb7563a90b3efc4e5752707c9 and f74524e7f0d58f249a156dd512bb553da6d14c324abee8d744ea27098048c310. Both passed rustfmt syntax only. They are not mounted, typechecked or executed; an authoritative 64-work, one-item fixture including empty groups and a group larger than five remains necessary.
