# Funded field projection source gap

The b2f7943f418d native emitter failed with 19 E0599 diagnostics in the Pack borrowed projection cursor: it expects `FieldProjectionSource` to quote view/key work and perform each view under a `RetainedAllocationEffect`. The current DSL source owner `🗣️dsl/🧬️schema/🛫️encode/🦀️.rs` SHA `05af9813b053fe2aae64291c84581291a2c992f6641ee551244efd2a08f7decf` has only unfunded `projection_view`, `projection_key` and `projection_key_view`. All three accessible retained cuts have the same owner without funded methods (20261228T153955205Z-13954-4f6vki); g1-m20 and g1-m21 reads timed out.

The caller contract is visible in `🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🧪️tests/💸️funded.rs`: quote before accessing a view; underfunded turns must not read or charge; settled work must be actual and no more than the quote. Key views may be paged. Both the Pack `BorrowedPackSource` and DSL `PrefixSource` currently forward only raw view/key and need to forward funded methods and identity, with prefix-adjusted paths for the latter.

A universal constant quote cannot be justified from the current source contract. The blanket source delegates into `DslField`, derived nested records/variants and collection implementations. Specifically `🪆️binding/🗂️ordered/🦀️.rs` uses `self.iter().nth(path[0])` for set members; the number visited grows with the requested ordinal. The neutral fixture `projection-ordinal-work.json` and independent SQLite recursive count pass (20261228T154116929Z-16846-y5leha), demonstrating that bounded ordinal cost, not one universal unit, must be funded. This model does not execute Rust collection code.

A sound repair requires an explicit source-owner work quotation and funded view/key traversal, including generated record/variant delegation and collection-specific bounded costs, then exact wrapper forwarding. Opaque external `FieldProjectionSource` implementations cannot be assumed constant-time. Defaulting to one unit would undercharge; returning an unsupported error for every unadapted source would change normal Flow serialization. Neither was installed. No production source changed or Rust build was run. The real emitter remains blocked pending coherent ownership/accounting implementation.


## Subsequent implementation and remaining quote limits

After the initial audit, the coordinated work added the funded source interface, value-independent static type/shape bounds and checked helpers to the DSL owner, explicit unsupported defaults for unknown owners, and bounds for standard and retained collection fields. Built-in nested containers and generated field/variant sources now forward paged key views; the coordinated Pack and DSL prefix adapters forward the same original source identity, quotes and funded views. Native and WASIP2 module readers resolved the DSL model boundary (13 files, 155844 bytes, 1490 active lines: 20261228T155108624Z-35333-4fbcak). The static contract fixture passed 11 assertions (20261228T154910549Z-31967-kc7q3j). Source matching is not a Rust type check. Native test witnesses were added by the relevant owners but were not run in this lane.

The initial ranked bounds are conservative. On a 64-bit target the BTreeMap rank-3 bound is 260 units before nesting or Pack work; OrderedSet rank 1 is 256. The shared WorkDebt atomic overspend limit is 256, though it does not cap a normal fully funded grant. Pack can combine two symbol source reads or up to four Body selections in one quote. A caller that cannot provide the full combined quote may not progress; actual release grant policy must be checked and no amount of repeated underfunded polling can settle that turn.

OrderedSet already exposes `key_at_rank` through the same retained AVL as its iterator, with a source-declared maximum height of `2 * usize::BITS`. Direct use avoids repeated iterator restarts and yields a rank-independent bounded access while preserving the ordered key. The neutral rank fixture's SQLite oracle passes and its intended source seam is red before this change (20261228T155353733Z-41477-czi812). A capture is currently underway; no edit to the source has been made after the capture started.

A later full solution for std BTreeMap requires an explicitly paid stable ranked index or a resumable original-source traversal; an opaque std iterator cannot safely be retained across ephemeral source loans without a sound lifetime/custody owner. Grouped Pack reads may themselves need staged settlement to meet small-work grants. Any index must be constructed incrementally under allocation/work admission, tied to the exact snapshot identity and retired or cancelled under the same owner. No fixed quote should be reduced below its proven traversal bound.


### OrderedSet direct ranked seam

After cut `64a6552eba3b` was sealed, live DSL `🪆️binding/🗂️ordered/🦀️.rs` replaced the repeated `iter().nth` with the existing `key_at_rank` and changed the one-member bound to the existing AVL maximum height of `2 * usize::BITS`. The two APIs use the same underlying ranked tree. Source SHA at edit: `8c2a0dd9f7055b03a4777987f3ca3596f4b713202b7b7efd1aaf4a156b30e413`. Neutral fixture and SQLite binary-sort oracle passed both cases after the expected red (20261228T155535788Z-44936-jgzghz). This does not execute Rust; the held release cut retains the old source and a later build is needed for this specific improvement.


### Mixed variant key bounds

Known scalar, text, expression and paged-byte `DslField` leaves now return the exact path refusal when asked for a key work bound. This lets the variant maximum skip an impossible scalar branch and retain the map branch's quote. The trait default for unknown owners still returns UnsupportedOwner, which the maximum propagates instead of skipping.

The neutral mixed-branch fixture uses SQLite as an independent selector and covers scalar/map, unknown/map and no-key cases. It passed together with the leaf source checks (21 assertions, 20261228T160119466Z-57411-h6nxt1) after the expected source red (20261228T160100379Z-56760-j67f0o). A focused native source witness was added in `🛫️encode/🧪️tests/🦀️.rs`; it checks the actual typed scalar and map bound helpers and unknown error propagation. Rust was not compiled or executed here.
