# Native XLSX window laws

The `--locked --offline` attempt stopped before compiling because `atoi_simd v0.18.1` was not cached. Retrying locked with network enabled compiled until `semio-framework-test-original-snapshot-owners` failed with E0432 on its direct `semio_framework_value_native_decoding_loan` import, and two consequent E0599 trait-method errors at lines 100 and 103. It exited 101; no window test ran.

Added the missing direct dependency to the test crate manifest and the exact dependency row in 100 tracked non-ticket workspace locks, including XLSX and Hub. All contained the loan package; see `snapshot-owners-locks.md`. Retry is waiting for the component build to release the guarded compiler slot.

Readiness: both tests read only their adjacent JSON via `include_str!` and instantiate six in-memory factory definitions. Neither needs external workbook files, services, locale/environment setup, or runtime downloads. Python's JSON parser independently reads both fixtures: four window kinds, one option and advanced-path object; two ambient tools, three interaction owners and two panel slots. Calamine is a root dev dependency but is not used directly by either test. Use network-enabled `--locked` after component build releases the guard.
