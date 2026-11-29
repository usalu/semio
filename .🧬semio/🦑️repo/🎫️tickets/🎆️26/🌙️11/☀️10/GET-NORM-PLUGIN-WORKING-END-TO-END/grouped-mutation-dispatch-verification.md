# Grouped mutation dispatch verification

EN 1993 is the active grouped Norm aggregate. The completed host and Wasm checks in the earlier run reached its grouped mutation crate successfully. The family-wide `repo limits` check found zero files or compile units above 85% of their ceilings across 3,272 files and 208 compile units. The pre-existing grouped dispatch expansion tests passed two cases, and the pre-existing value derive test passed four. The earlier native EN 1993 mutation test compilation stopped in `semio-plugin-interaction` on an unresolved `protocol::LocalInteractionQueryReplyRef` export. The subsequent plugin probe completed.

EN 1998 and EN 1999 identify variants in a `mutation` field. The value derive now accepts an explicit discriminator on the grouped root through `#[value(grouped, tag = "mutation")]`. Each child declares `#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]` so that its roster and decoder use the same names. Both owned and controlled decoding borrow the discriminator and forward the complete value to the group that owns it. The language-neutral fixture tests the original flat encoding through Serde, group selection for each owner and malformed inputs.

The EN 1993 aggregate enables its Serde derives through `test-support`. That feature forwards Serde support to the owning group crates. A single-package unit test enables `cfg(test)` only on the aggregate itself and uses the first-party value codec.

The focused Cargo request waited more than 11 minutes at the repository capacity gate. The authorized native fallback used the retained repository dependency cohort and compiled only the changed derive expansion, the proc macro and the integration test. The retained pre-change macro rejected `insertTaper` in the second group, producing four passes and one failure. The current macro passed all five tests against the same dependencies, including both ordinary and controlled decoding through the internally tagged fixture. `git diff --check` and the derive source-size check passed. The redundant Cargo request was cancelled while still queued. The serial nested Norm queue owns the full EN 1993 suite.

The fallback is reproducible with `verify-grouped-mutations-native.py` and a retained `prototype/build` directory containing the native Cargo dependency cohort.

## Additional grouped families

| Aggregate | Leaves | Owning groups | Largest group | Previous host MiB | Grouped host MiB | Previous WASI MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| EN 1991 | 324 | 64 | 10 | 1,759 | 747 | 1,416 |
| EN 1998 | 368 | 70 | 8 | 2,109 | Pending | 2,045 |
| EN 1999 | 219 | 49 | 7 | 1,795 | 1,045 | 1,681 |

Each aggregate delegates to the existing mutation owner crates. EN 1991 retains its externally tagged JSON. EN 1998 and EN 1999 retain the `mutation` discriminator and camel-case leaf tags. A source comparison removed only the new typed group wrappers and found all 368 EN 1998 and 219 EN 1999 authored text print and parse definitions identical to their original definitions. Binary encoding and decoding continue to call the same text and protocol owners.

All four grouped roots use `order = KINDS`, with `KINDS` in their existing oracle catalogue order. The current derive expansion compiled on macOS with retained native dependencies. A compiled probe of the emitted permutation preserved all 1,605 real kind rows across the four families. Syn parsed 349 current Rust owner, codec and caller files. The three family workspaces, the hub and the Norm bridge resolved with their offline locked Cargo graphs. A scratch resolution of the fleet fixture sweep proposed no changes to the three grouped mutation package rows. Its locked run remains affected by unrelated dependency drift in drawing, diff rows and other packages.

The first EN 1991 native build compiled all 64 groups and the production aggregate. The compiler recorded 783,302,656 bytes (747 MiB) peak RSS for the aggregate, down from 1,759 MiB. The measurement came from the compiled library's recorded unit key `6bbf5a8618deda1adb8bcc7fb3684727ca336be83a274d40c30c5e52ed41cac3`. The unit test build stopped at an undeclared `semio-os-store-test-support` dependency in the existing demo case test. The mutation crate now declares that dev dependency and its workspace lock resolves offline. The corrected retry stopped in `semio-os-store-text-io` because its snapshot-pack call passed a cancellation closure to a cursor compiled from a five-argument signature. The live cursor now accepts the closure. A direct retained-library replay could not link because its exact VCS artifact had already been reclaimed.

The EN 1999 native build compiled all 49 groups and the production aggregate. The compiler recorded 1,095,892,992 bytes (1,045 MiB) peak RSS for its library under unit key `39187b2b35ad90f6077552ced623ec5c3e89d8e3d63f78d779a21b6dbd5e9351`. This build also compiled the `semio-os-store-text-io` dependency that blocked the EN 1991 retry. All 12 aggregate unit tests passed, including the authored kinds and payload laws. The independent committed-vector test passed against the grouped production codec.

The native EN 1999 aggregate test executable and the separate `mutation_vectors` executable peaked at 1,834 MiB and 2,916 MiB respectively during compilation. Those are separate units from the measured production library and generated compiler ceiling warnings despite their passing test results.

The in-progress EN 1999 WASI build keeps its compiler reservation. The focused native vector checks for EN 1998 and EN 1991 wait in series for the host capacity gate through `verify-grouped-norm-families.py en1998:native-vectors en1991:native-vectors`. The full EN 1998 native laws and WASI build remain queued after the EN 1999 WASI build.
