# Model Operation Wire Native Law

The current native `semio-s-artifact-stdio-semio-model-io` library test `authored_model_element_forward_and_inverse_are_received_from_their_wire` passed: 1 passed, 0 failed, 42 filtered. The warmed `/Users/ueli/t/cad-test` and `/Users/ueli/t/cad-test-b` target was run with the ticket admission at 2048 MiB. Full output: `🗑️generated/link-model-operation-wire-retry1.log`.

The initial run compiled past the paged migration but found six missing trait imports in two unrelated library test modules. Added `OpBinary` and `OpText` to the Model mutation unit tests and `WindowKit` to the Model viewer main-window unit test. The requested operation-wire test then compiled, linked, and passed.

## Full linked Model IO suite

The same linked executable was run without a test filter under its package working directory, with `RUST_MIN_STACK=67108864` and ticket-local `TMPDIR`; zero-test matching was explicitly treated as failure. It ran 43 tests: 40 passed and 3 failed. The focused authored Model forward/inverse wire law passed again.

- `history_edits_end_to_end`: the census found zero committed and zero derived editable cases under its resolved fixture directory.
- `diff_grammar_conformance_law`: the grammar rejected the emitted added spatial-node diff.
- `kinds_match_the_enum_and_the_catalog`: `KINDS[1]` is `remove-spatial-node` while the corresponding wire tag emits `insert-spatial-node`.

These are distinct Model fixture, grammar and catalog problems outside the requested focused CAD/native wire route. Full output: `🗑️generated/model-io-full-linked.log`.

## Follow-up: catalog, grammar and fixture discovery

The protocol uses sparse tags 1–9 and 11–13. The catalog order was correct; its test incorrectly used the wire tag as a zero-based list index. The test now compares each printed name with the catalog and its declared protocol tag, retaining all existing wire meanings. The Model diff grammar and its EBNF mirror now include the `index:` prefix emitted for additions to all three collections. Both native laws pass on the current source, as does the authored forward/inverse wire law.

The history acceptance macro previously resolved `../..` from the IO package to the IO directory, not the Model fixture root. It now finds the nearest Model fixture ancestor, supporting both the composed IO and standalone package layouts. This discovers real cases and exposes two independent runtime owner refusals: conflict archive initialization requires its installed native semantic producer, and basic edit replay requires installed semantic and retirement issuers. The full rerun passed 41 of 43 tests; the two history acceptance laws failed on those respective refusals. The native output is `🗑️generated/link-model-laws-catalog-grammar-retry.log`.

## Typed Model history owner fix

The history fixture uses `new_app_with_registry_and_members`, which calls the normal typed `VcsArtifactApp::with_registry_boxed` and settles the same store constructor. `SemioModelEditor` inherited the retirement-only catalog default; it did not provide the native replay preparation issuer needed by report and history-bearing archive initialization. The editor now overrides the catalog source demand and constructor with the existing bounded cold-replay catalog, matching the established CAD editor pattern. This uses Model’s existing mutation semantics, wire codecs and retirement authorities.

Both previously failing Model history laws passed on the current source, including edit preview/withdrawal/restore/reload and conflict resolution/finalization/reload (`🗑️generated/link-model-history-owners-current.log`: 2 passed). The same freshly linked executable then passed the full Model IO suite with package cwd and configured stack: **43 passed, 0 failed, 0 filtered** (`🗑️generated/model-io-history-owners-full.log`). This includes the wire, catalog and grammar laws.
