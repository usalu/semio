# Descriptor source admission memory audit

The exact 1e0a playground run `20261216T165344987Z-17666-l5y9s9` finished the first 518-unit source walk, then exited 143 during repeat admission. Warden reported 1,616 MiB charged to the app driver and `swap-ceiling` under critical host pressure. The 1,792 MiB retry admitted at 7,440 MiB host availability.

The native builder retains initial planning and facts while each recheck captures a fresh graph. It admits sources again, checks the generated selection, and compares exact graph and final build identities around target-lease and verification boundaries. These checks cover source or plan drift while the run waits or changes phase.

Each source walk creates its own reader, raw-file cache bounded at 256 MiB, analysis memo bounded at 64 million text characters, and closure map. Reference and output objects are additional to the analysis text budget. Reader and local analysis cache references end with a walk, so asynchronous reclamation can overlap a later walk. This audit identified candidate lifetimes and did not measure their contribution to the charged peak. The existing per-unit source memo remains in use with its own validation. A lower cache budget would need to preserve the same read authorization, ancestry, file identities, closure and drift checks. The retry keeps the source and build checks intact.
