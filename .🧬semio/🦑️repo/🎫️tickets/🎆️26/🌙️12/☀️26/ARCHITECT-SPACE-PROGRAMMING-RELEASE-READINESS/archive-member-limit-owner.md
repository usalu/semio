# Document archive member limit

The native Architect panel request reached the OS store and failed before running tests with E0432 under `20261226T232407296Z-27338-2y5y6u`. The decode-page module no longer owned the document archive member limit, but the store still re-exported it and the plugin's archive loader used that re-export.

The plugin loader now uses the member extent predicate and limit from the archive protocol schema. It retains the localized member-too-large fault and its ordinal, size, and maximum fields. The stale store re-export was removed. The existing native archive refusal regression already uses the same protocol limit. The artifact-envelope decoder's separate bounds were not changed.

Both Rust files parsed under `20261227T002052177Z-99469-yo08g4`. Ajv and the independent TypeScript wire contract agreed with all five neutral boundary cases under `20261227T002052168Z-99470-qt5mg0`. The corrected panel compile was requested under `20261227T002110110Z-892-333846`; these focused checks do not prove that the entire workspace compiles.
