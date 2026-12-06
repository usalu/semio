# Wildcard tool discovery

The Rust package locator now sorts installation names once per wildcard traversal and builds each candidate path only as its consumer requests it. The TypeScript reference uses the same ordering and yields candidates individually. Both continue to visit explicit roots before wildcard installations. The order is the UTF-8 byte order of the installation name.

The shared fixture contains 512 installation names, created in reverse order. SQLite independently sorted them by their bytes. The allocation probe compiled the actual Rust iterator and counted the bytes requested through the global allocator while consuming one match and while traversing all names. Each number comes from a fresh process. The count includes directory enumeration, sorting and path construction, and excludes test setup. It measures cumulative allocated bytes rather than peak RSS or CLI startup time.

| Candidates consumed | Previous allocated bytes | Revised allocated bytes |
|---|---:|---:|
| 1 | 563,310 | 27,762 |
| 512 | 563,310 | 291,438 |

Both versions selected the same first and last paths. The Rust framework suite passed 8 tests and the independent TypeScript suite passed 40 tests and 149 assertions. The current shared CLI link is being checked separately against the public inventory for first, last and missing matches.
