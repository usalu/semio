# Browser Store custody closure

The Browser Store records pending, active and retiring custody in the same record transactions as document creation, archive publication and purge. Each operation requires the live document lock permit and the exact generation. A writer claim records that generation alongside the writer epoch. Purge leaves a retiring journal record until the controlled recovery caller has obtained and checked a complete blob-holder acknowledgement. Recovery scans through the bounded record page port; IndexedDB does not materialize the full journal.

The acknowledgement is a structural input check. Its authority comes from the controlled recovery caller obtaining it from the blob holder while the exact document permit remains live; the structure alone does not authenticate the storage service. Native retained range delivery remains refused.

The migrated library suite exercises archive publication, identity collisions, copying, blob holds, rollback and cancellation using scoped writes and generation-bound holders. The combined core, library, archive lane and retirement run passed 72 tests; the deletion lock, image custody and sweep suites passed 17 more. Strict TypeScript checking passed for the Browser Store core, IndexedDB adapter, library and archive lane after the coordinating worker fixed the schema and thumbnail gaps.
