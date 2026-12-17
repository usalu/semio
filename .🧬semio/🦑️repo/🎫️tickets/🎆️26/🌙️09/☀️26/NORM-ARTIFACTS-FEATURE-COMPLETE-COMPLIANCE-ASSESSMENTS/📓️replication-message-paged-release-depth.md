# Replication Final-Message Paged Release Depth

The restored final-selection source quote follows the retained paged list's actual release path. One accumulated message creates a leaf; after the selection has drained it, the leaf release quotes depth 3 (paged-list release begins at depth 2 and adds the leaf). The new neutral fixture and Rust regression drive this real source to the `Pages` output phase, check that depth 2 preserves the page and pending output, then grant the quoted depth and finish while preserving the original row. Existing publication selection tests use vector sources and do not reach this paged-source path.

The fixture's numeric relationship was independently read with SQLite 3.50.4: `(release depth, underfunded depth, rows, underfunded < release) = (3, 2, 1, 1)`; this validates the neutral fixture only, not the Rust release behavior. No compiler was run while component builds occupy the lanes. The required focused native test is:

```sh
repo test-rust --language=en semio_framework_replication_mutation_messages::message_selection::tests::paged_final_selection_quotes_release_depth_and_preserves_pending_output
```

The test remains uncompiled and unexecuted at this point. No production code was changed.
