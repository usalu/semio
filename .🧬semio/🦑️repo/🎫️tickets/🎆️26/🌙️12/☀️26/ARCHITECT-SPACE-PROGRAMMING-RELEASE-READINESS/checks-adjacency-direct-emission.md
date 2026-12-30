# Direct adjacency diagnostic emission

The synchronous mounted validation path now pushes adjacency conflict diagnostics directly from the existing ordered conflict visitor into its final result vector. Previously it first accumulated a full Vec<AdjacencyConflict>, including a cloned second ID per conflict, then converted and discarded it. The direct path retains the visitor's indexed pair search, exact order, severity, first ID and localized message, without a second complete conflict vector. No allocation or latency benchmark was run.

The native regression compares the full diagnostic suffix against a separately collected conflict result in both locales. Existing language-neutral page and count fixtures independently checked with SQLite passed 2 tests / 14 assertions (20261228T193116214Z-3649-88l072); they do not execute the Rust implementation. The native regression was not compiled or run under the active publisher.

This does not yield or cancel: the visitor still constructs an entire borrowed pair index and traverses all conflicts in a bounded-first-step reducer. A genuine retained worker needs an owned, paid, cancellation-aware pair-index build and traversal, as well as result publication fencing and bounded retirement. Naively iterating all row pairs without that index would regress sparse workloads to quadratic work; no unused cursor was introduced.
