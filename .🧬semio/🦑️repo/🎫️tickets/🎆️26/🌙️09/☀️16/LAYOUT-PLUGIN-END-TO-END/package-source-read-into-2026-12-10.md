# Package Source Read Into — 2026-12-10

Event Log RecordSource::read_into reads directly into a caller buffer through checked physical extents, with no intermediate page or extent-list allocation. It preserves generation and mutation fencing under the exclusive log lock and checks cancellation before each extent. A failed or cancelled read may have changed a caller-provided buffer; the DB callers use private 16 KiB stack scratch and publish only after success, so no partial page escapes. There is no alignment requirement. Positional file reads and memory copies use the same path. Mutex acquisition and an in-progress OS read remain non-interruptible; the DB executor currently passes Control::NONE. Refresh can still allocate its replay window, and index lookup still constructs a transient key.

Log and SQLite source executors use the scratch buffer and reserve retained owner credit for all 32 source keys. SQLite also credits every possible concurrent PayloadGet cursor key. Tests cover fixture pages, a range crossing two extents, cancellation and limit; an independent Node SQLite query produced the same crossing bytes. No Rust build or test ran here.

Files: Event Log backing, index, module and tests; Log and SQLite task executors and source executors.
