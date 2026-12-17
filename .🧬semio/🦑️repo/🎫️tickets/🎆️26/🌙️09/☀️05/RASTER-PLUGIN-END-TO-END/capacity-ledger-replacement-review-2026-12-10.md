# Capacity Ledger Replacement Review

Run 20261210T153723023Z-95203-x2gm6x failed while waiting for capacity with an owned-file Boundary on grant m5ugg3VYR6jVH6z4WmpOsQ. A subsequent read-only capacity status succeeded and identified that grant as the active GC maintenance owner. The named row later disappeared after the maintenance grant ended; no active ledger or daemon was removed.

The native owned-file reader opens the row and then checks its descriptor link count. Ledger publications replace rows by rename. An isolated same-volume rename-over-open experiment in this ticket showed the old open descriptor with zero links and the new path with one link. This is compatible with the failure but the failed descriptor was not captured, so the exact incident is not proven.

The owned byte reader now reports Conflict for a regular same-volume descriptor whose link count has fallen to zero, while preserving Boundary for multiple links, directories and wrong volumes. The ledger already converts Conflict to WouldBlock and the admission gate retries WouldBlock as ledger contention. A Unix regression and neutral JSON fixture cover the actual open-then-rename sequence; existing tests cover hard-link and wrong-volume refusal. The regression has not been run while the managed compiler is occupied.

Safe recovery: retry through the normal capacity gate after current GC and memory pressure settle; preserve the active ledger and let its owner retire the grant. A retry of the currently installed binary does not include this source fix until the managed tool is rebuilt.

Managed manifest-qualified regression run 20261210T161535970Z-9575-dfj0rp is queued for memory capacity. Exact selector: `tests::replaced_open_owned_file_reports_conflict`. No compiler has started as of the latest check.

The managed Cargo run compiled and selected the exact test, but failed before its assertion because `SEMIO_TEST_ARTIFACT_DIR` was not set. The fixture explicitly requires this environment variable and creates its own test subdirectory; there is no evidence the wrapper removed a supplied value. The cached test binary was then executed via `repo tools exec --light` with that variable set to a ticket-generated directory: run 20261210T163446220Z-49408-lwtd1r passed 1 test (69 filtered), without another compiler invocation.
