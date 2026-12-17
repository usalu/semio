# Live scene replay audit

The live mounted scene implementation checks the candidate identity and job before advancing (`scene/🧵️mounted/🦀️.rs:214–220`) and checks snapshot generation/revision authority both before scene patch and publication (`:237–255`). A stale source is discarded and fails instead of publishing. A displaced candidate is cancelled.

The delta key comparison (`scene/🔑️keys/🦀️.rs:98–105`) requires equal full asset digest, refuses changed image/trace roots, changed root identity and layer count, and expands Boolean dependencies. The `EditorSources` patch (`scene/🧵️mounted/🦀️.rs:184–209`) also checks the previous projection and complete authenticated lane before moving it and rebinding to the candidate identity/job. This review found no concrete stale raster replay from those paths. The review does not establish collision-free hashing or validate runtime races; mounted regression remains necessary.

Managed build `wSdQqmH`, checked while running, had no line beginning `error` through 60,679 log lines. The last observed compiler messages were warnings; this is not a successful build receipt.
