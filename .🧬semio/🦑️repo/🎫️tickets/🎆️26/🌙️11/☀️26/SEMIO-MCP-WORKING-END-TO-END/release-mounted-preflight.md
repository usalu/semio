# Release Mounted Preflight

Release run `20261220T015417181Z-41382-to74m2` failed in `requireRepositoryCompilerCaseV1`, called from `withRepositoryCargoPreparationV1` during the preparation subprocess. This guard rejected the mounted-image backend before testing the actual case-sensitive APFS volume. This was separate from the published-reader opener corrected earlier.

The preparation guard now probes the actual mounted root with the issued cancellation signal and admits only a case-sensitive Darwin image. Unknown backends and case-folding mounted and directory partitions remain refused. The later compiler-store opening still rechecks canonical custody and exact substrate binding before use; the preliminary probe does not replace that admission.

The new neutral fixture failed before the change on the sensitive mounted case. Afterward, the lane-case, existing custody preflight and actual compiler opener suites passed 10 tests and 326 assertions, including SQLite comparisons. The production change is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts`; the regression is in its `🧪️tests/🪢️lane-case` folder. No release build was started by this investigation. Rerun the same official release target when its existing resource contention permits to verify the real preparation and compilation path.
