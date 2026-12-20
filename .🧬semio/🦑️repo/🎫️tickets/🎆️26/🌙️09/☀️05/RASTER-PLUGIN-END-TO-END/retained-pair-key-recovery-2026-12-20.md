# Retained Pair Key Owner Recovery

The browser descriptor compile failed on pair-key reexports whose lower list-diff owner was stale. Recovered the coherent g1-m07 authored owner after verifying its SHA-256 and the live pre-edit digest, and aligned list-editor and retained reexports with it. The restored owner includes length-framed pair keys and bounded paged UTF-8 cursors. The kernel now reexports the key surface through the existing replication `retained` module; the reexport chain was checked statically.

Added a four-case language-neutral UTF-8 framing fixture and Rust law comparing byte reads with cursor stepping. The independent Python `struct.pack` oracle passed all four cases (run `20261220T101036428Z-29652-odl3a5`); Rust tests and canonical browser/native compiles remain pending. A separate static search found no concrete `ListDeltaView` impl in the live tree; that may affect future instantiation and is not established by this check.

Production Puzzle2d and Puzzle5d retained diffs instantiate the generic list owner and require `ListDeltaView`; the framework Vec/Paged list and nest laws do too. The authenticated g1-m07 `list_delta!` source differed from live only by the missing 23-line authored trait implementation. Restored that exact bridge in the native macro arm; its existing dependency and reexport were already in place. No Rust compile was run.
