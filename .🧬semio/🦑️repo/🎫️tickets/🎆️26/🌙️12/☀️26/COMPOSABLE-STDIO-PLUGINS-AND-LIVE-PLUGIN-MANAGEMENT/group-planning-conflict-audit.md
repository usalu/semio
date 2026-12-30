# Group planning retained conflict audit

The six `g1-m11` retained versions were retrieved by SHA through `repo replica conflicts` into this ticket's generated directory and compared with the current files. No production implementation was replaced.

| File | Retained SHA prefix | Finding |
| --- | --- | --- |
| group-steps.ts | 1703dd28 | The former runner stopped at the first failed or refused member. The live runner explicitly continues independent branches, blocks dependents, waits and retries in-flight owners, and accounts for post-commit failures. Restoring the old file would discard those later behaviors. |
| group-steps.test.ts | 536648fa | Live tests retain retry and cancellation cases and add independent work, blocked dependents, committed counts, and cleanup failures. The old stop-first assertions conflict with the newer independent-branch contract. |
| group-entries.test.ts | c3c0a512 | Live tests cover current discovery, cancellation before and during listing, Ajv fixture validation and SQLite metadata precedence. The former textual replan assertion referred to removed function names; current lifecycle's `groupCanRetire` recomputes selection and protection and is passed as the uninstall guard. |
| group-entries.cases.json | 1f8bb707 | Existing cases cover catalog, retained and loaded precedence, omitted metadata and remote instances. Restored the distinct retained dynamic owner replaced by a newly admitted owner, including its changed URL and explicit tags and dependencies. Current fixture validation and SQLite oracle exercise the added vector. |
| candidate-dependencies.cases.json | 49fcff10 | All eight retained vectors are present with the renamed `expected` field. |
| manifest-publication.ts | 6f67fb2c | The live owner supersedes the older one-entry callback with identity-scoped release and atomic predecessor-checked batch publication. Restoring it would remove later ownership guarantees. |

The retained version's empty arrays for omitted live manifest metadata differ from the live projection, which removes the properties; the current vector tests that clearing behavior. This audit did not establish a need to alter production semantics. No heavy build was started.

The focused `repo test-file` run `20261229T133816461Z-73968-xo03x4` is waiting for host capacity; no test result is claimed yet.

The focused `repo test-file` run `20261229T133816461Z-73968-xo03x4` subsequently passed 14 tests and 31 assertions on snapshot `2961adfce8f9`; an unrelated candidate-dependencies test changed while the snapshot ran.
