# Graph generator preparation custody

The Trinity graph catalog scans its artifact root, including its own `🤖️generated` output. Manifest discovery recorded the output directories as source discovery observations. Publication then changed those directory entries, and preparation completion rejected the producer’s own write as a source edit.

Graph projection now excludes only the exact root-relative output subtree from manifest discovery. Generation establishes that physical output directory before discovery, so a cold output does not change an ancestor roster after observation. Path containment and no-follow checks remain enforced; sibling discovery and exact generated-file custody remain active.

The language-neutral fixture and independent fast-glob oracle failed on the self-discovery before the change (run 20261226T233521422Z-26462-7d3sfi). Focused output and existing admission tests passed 3 tests, 20 assertions (20261226T233620880Z-28524-ppbptn); the final focused output tests passed 2 tests, 8 assertions (20261226T233716742Z-30405-5wiy6g). A broader Graph suite was cancelled after it exposed two separate existing failures: a missing canonical graph crate dependency and preview imports of repo-specific owners. Its admission and projection cases passed before cancellation. No live Cargo output or heavy graph was started.
