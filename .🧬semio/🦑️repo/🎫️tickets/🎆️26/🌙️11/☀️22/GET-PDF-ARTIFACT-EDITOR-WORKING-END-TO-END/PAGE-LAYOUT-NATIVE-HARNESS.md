# Page layout native differential harness

`page-layout-native.cjs` reads current source and the ticket candidate patch, extracts the actual original `row_of`, `page_rects`, `PageSheet::arranged` and `page_at`, candidate traversal, invariant and hit path, and the actual PageViewport / visible_page_box implementation. It builds a detached Rust test program in memory with minimal PDF page and snapshot containers. Prepare-only extraction passed; this checks source anchors and JavaScript syntax, not Rust syntax, types or behavior.

The native tests use the seven existing neutral page-spread cases, crop/user-unit/90/270/180 rotation, signed zero, nonfinite/extreme and empty vectors. They compare every original and candidate viewport rectangle using `f64::to_bits`, compare page_at outcomes for representative points, count actual unplaced viewport construction and one invariant-push attempt per page, and report those counters. This is a differential fixture, not a p95 benchmark or the full mounted product. The previously passing SQLite/JavaScript fixture is an independent model oracle.

The host showed negative 1351 MB spare and three waiters, so the 256 MiB native job was not queued. When admission has room, from the checkout run:

```text
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea repo capacity run --memory=256 -- /Users/ueli/.local/share/semio/node/v24.22.3/bin/node .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/page-layout-native.cjs --run
```

The wrapper uses the pinned nightly and cleans only its own generated Rust test source and binary. The command above is the current macOS tool path; other platforms should use the repository-managed Node path selected for that host. No product files were changed. Compilation and native results remain unverified until the managed run succeeds.
