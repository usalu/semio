# History Archive Seed Stall

The sampled `history_edits_end_to_end` stack is still seeding its initial document through `acceptance_seeded`, `load_document_text` and `settle_document_archive_load_observed`; it has not reached history replay. Two samples place it respectively in snapshot-read return discovery and the funded store replacement worker. Those samples establish where time is spent but do not identify a stalled state or receipt.

The shared fixture only reports its existing detailed archive and replacement diagnostic after 45,000 unchanged-record polls. A temporary `SEMIO_FIXTURE_ARCHIVE_TRACE` enabled a bounded diagnostic for the first eight and every thousandth poll, including archive and replacement states, worker, grant, funding and work. The temporary diagnostic was removed after identifying the repeated scenarios.

A 15-second run of the prior compiled binary with runtime diagnostics showed 27,996 `receiving:ran` entries and no `quantum-clipped-by-turn-limit` events. Its single compact archive observation was Pending / DecodeParent with a live history owner; this is only an initial observation and does not establish a stuck owner.

The later bounded trace contains 49 completed independent archive loads; each reaches `Ready` on the third poll. Replacement IDs reached 3136, and the next archive was progressing. The apparent long-running test is a sequence of acceptance-census scenarios, not a single stalled archive or replay.

The full focused history law later passed in 144.18 seconds across 29 editable leaves.
