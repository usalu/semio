# Plugin glue help safety

A read-only census found no generated-subset-inventory.txt files in the current plugin Rust package paths. The old summary counted discovered subset references before checking whether a plugin had Rust glue, so its “wrote inventory” text did not establish that any file was written.

The Rust generator now parses help and rejects invalid arguments before loading taxonomy or touching inventory. A plugin filter alone remains a dry run; writing requires --write. Conflicting dry and write switches are rejected. The generator test covers help, invalid and conflicting switches, filtered dry runs, explicit writes, and help with no taxonomy. Before the fix, --help was treated as a write request, so the sentinel test would fail.

The Rust tests were not run during the descriptor publisher's capacity-sensitive work. Run the generator module's tests through repo when capacity permits; the existing installed CLI still has the old behavior until rebuilt.
