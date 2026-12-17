# Reserved Paste Loaned Shared-Formula Replay and Comparison

The staged replay accepts an exact retained text loan, allowing multiple followers to reuse the same master expression. Each step validates the original Source turn, projection identity and byte extent. Extent matters because the current native projection identity records the address and discriminator without the length of an unsized slice. The fixture rejects a shorter loan at the same address as well as a changed lease, address or Source turn.

Both owned and loaned replay now use one common parser and account for the parser and output phase update in one funded item. The owned caller still transfers its allocation and closes it after the translated output. The loaned caller never owns or releases master text. The comparison path uses the same translator with two exact expression loans and streams scalars straight into equality. It allocates no output and stops on the first difference; matching requires exhaustion of both expressions.

Run `20261213T003735341Z-22901-l9c8vc` passed 12 tests in the focused native fixture. OpenPyXL independently generated 169 signed offsets from one master expression. The suite reused that one loan and checked emitted values, exact allocation accounting, zero-allocation comparison, truncation and extra-suffix refusal, short grants, Unicode and off-grid edges, and cancellation. The early-mismatch case settled in fewer than 24 fixture turns where the equal long formula needed over 2,048. The earlier fixture assumed a single retained item would be refused on output transfer; the revised law verifies that zero items refuses and one item successfully transfers. The full run used the real Source identity alongside a modeled effect and text loan. The three managed validations were freshly polled and were still live in capacity admission.

The new replay and comparison are isolated under `🗑️generated/master-loaned-replay`. The Store must produce the exact scoped master text alias, and the paste planner must call the comparison for an incoming formula and use its answer before mutation. The directory needs an authorized, paid storage and lookup adapter. Fragmented expressions still need a scoped reuse owner. The fixture is independent evidence of logical behavior and allocation count, without a native Store or effect-bank Work proof. The live shared tree has not been changed.

Preimage and candidate digests

- `formula-replay/replay.rs` ae87736f5b5bdd242cdd72761f8a1a64232db356a225922b72ff27cd3e3b6da5
- `master-loaned-replay/replay.rs` f70ef71dc96aaea1f7de0785a393c114538085c17fd5a75efb984567fa05815f
- `master-loaned-replay/compare.rs` 72a3ada731a05e29a98df1c676d01bb82487622df04d8a0dab2ed9dd5ff4afeb
- `master-loaned-replay/oracle.py` b2bf17529738bf23f52309a4d8eaac33296926675545502c522c90b3add85751
- `master-loaned-replay/followers.tsv` 2c14d09420d74d94d49fe32740b27809b2955a73d2f17fd21d453e170fb77fbf
