# Hydration Receiving Quote Review

The hydration owner quotes one item and the cursor's next demand on copy, capacity, release and depth, with next work, then applies `invocation_extent` before `with_native_receiving_exact`. This widens copy for the original invocation reply handoff and adds its one work unit. The exact scope either obtains the whole quote or waits. Reserving `work.max(1)` can exceed a zero-work no-progress request by one, but reservation alone does not establish an extra actual charge.

Raster's `ConvertedOperationReceiving` forwards the inner demand and work until its mirror is ready, quotes mirror metadata and its step work for the transfer, and then uses Raster's conversion demand/work for each conversion step. Raster's cold conversion helper independently uses a one-item grant for the same conversion. Ordinary conversion reports one copied item per step; its delegated selection builder follows individually quoted frontiers, while owned image birth quotes two work units. When the typed output is ready, `demands` returns output metadata and `take_into` reports one item and one work unit; the hydration ready branch supplies at least the output option copy extent and depth one. No specific undercharge or reproducible regression was established from source.

The new neutral fixture tests one synthetic indivisible capacity/work quote; it does not exercise the actual Raster receiver's mirror, conversion, selection, image birth and ready-publication transitions. Those remain the meaningful runtime verification boundary. No build was started.

## Native Test Bookmarks

`repo test-rust semio_os_store_document::persisted_document_hydration::original_mutation::receiving_quote_tests::exact_mutation_scope_quotes_next_indivisible_capacity_and_work` selects the exact unit law, package `semio-os-store-document`, manifest `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/Cargo.toml`.

`repo test-rust semio_os_store_sync_tests_2::supersede_replay_tests::a_member_document_with_supersessions_hydrates_to_its_superseded_state` selects a real pack/SPR hydrated replay with forward and inverse edits and checks the resulting snapshot, inverses and revision. It uses DemoSnapshot/DemoMutation doubles, not Raster's converted receiver. Neither selector was run here.
