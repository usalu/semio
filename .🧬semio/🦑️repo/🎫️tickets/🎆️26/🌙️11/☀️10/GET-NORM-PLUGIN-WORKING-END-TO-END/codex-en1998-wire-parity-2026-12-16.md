# EN 1998 Wire Parity

The Norm wire suite stopped while registering EN 1998 because 12 payload schemas shared their IDs with a second full mutation leaf. Each pair contained the same six files. Five payload and implementation files matched byte for byte, and mutation metadata differed only in its physical owner path. The schema catalogue and test fixtures used one path while the Rust and TypeScript imports used the other.

The catalogue paths now own each operation. The four Rust module lists, TypeScript aggregate, mutation taxonomy, oracle manifest, Gherkin fixture references and DSL schema document index reference the same paths. This removed 72 redundant files while preserving every schema ID, action kind, aggregate variant and binary tag.

The next focused run loaded the schemas and identified 36 fixtures for the 12 operations that lacked the required tank shell collection. The snapshots now carry an empty collection, and the diffs carry an empty row delta. These operations do not change tank shell assessments.

- EN 1998 wire suite passed 1,622 tests with zero failures in `20261216T124959195Z-90472-k912wj`.
- `repo schema twins check --under ✏️s/🔌️plugins/📕️norm --only typescript --strict` reported all 2,654 twins identical after the scoped EN 1998 regeneration, which also restored the shell assessment TypeScript decoder from its authored schema.
- The in-process drift test uses the live generator. It required a further generated `NormJson` import that the promoted command-line generator did not emit. The scoped live regeneration ran in `20261216T125436108Z-96022-93d2p9`; the in-process drift and ISO part-number oracle tests both passed in `20261216T125543920Z-97420-u004uf`. The drift assertion now reports the affected paths and differing lines.
- `repo limits --strict` accepted the four Rust module lists and their five compile units.
- The hosted release run had already captured its immutable source. These fixes have been verified against the live sources by the tool-neutral fixtures. A fresh hosted build and Rust compilation still need their own results.
