# Waiting tree projection

The artifact tree used to collect every waiting instance before handing its rows to the window. It now stores part extents and sorted distinct placed-copy indices, and resolves only requested rows by binary search. The window retains the original total, order, exact selection IDs, linear-mode behavior, and instance cap. Memory for the waiting projection scales with parts and placements rather than declared waiting quantity.

The unit test compares indexed results with the existing lazy enumeration on a 100,000-copy catalogue and checks every entry in a smaller catalogue. The selection topology still enumerates every waiting instance and remains a separate read-to-display cost.

The protocol constraint is `DomainTopology { ordered: Vec<TopologyNode> }` in `🧰️framework/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs`; it has no lazy, ranged, or virtual node representation. Replacing it requires a coordinated framework protocol change to preserve exact selection behavior.

The independent `waiting-projection-harness` embeds the production helper and compares a 100,000-copy catalogue, including the final page, duplicate and out-of-range placements, against set-based enumeration. Its cargo run and the repository test runner were queued behind machine capacity and were cancelled without a result.
