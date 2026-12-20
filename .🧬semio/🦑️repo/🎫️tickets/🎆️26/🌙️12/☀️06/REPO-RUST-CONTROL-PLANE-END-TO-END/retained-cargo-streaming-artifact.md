# Retained Cargo Output Streaming

The retained exact Rust test worker consumes Cargo stdout once. The existing bounded UTF-8 line reader validates framing and the shared schema sets the aggregate raw ceiling to 16 MiB. The relay parses each record once, sends it to the typed artifact selection, and retains the existing provenance inputs. The artifact selector keeps the selected path and completion flag. The worker no longer keeps a second copy of Cargo stdout or decodes and parses that copy after Cargo exits.

An output validation failure terminates the owned child with the existing process-tree routine and still settles provenance and lease cleanup. A usable executable requires successful Cargo completion, one exact package and target, the issued source path and an artifact inside the admitted target directory. The libtest terminal still uses its separate small bound.

The retained suite passed 12 tests and 423 assertions after the independent Python executable-plan oracle included the exact request carried by the plan. The separately owned pin test passed six assertions in its own Bun process. Its build-test envelope and the capacity fixture's envelope each require a single declaration per process. The raw folder invocation initially exposed both the oracle difference and the two-envelope collision.

The neutral stream cases check split UTF-8 and JSON frames, total bytes, incomplete records and invalid UTF-8. SQLite independently checks raw size and final line-feed framing, and the platform UTF-8 check independently verifies the byte encoding. A producer-pull test verifies that the reader yields each complete frame before requesting the next chunk. The live release is an earlier cut. No integrated Cargo test or signed release is claimed here.
