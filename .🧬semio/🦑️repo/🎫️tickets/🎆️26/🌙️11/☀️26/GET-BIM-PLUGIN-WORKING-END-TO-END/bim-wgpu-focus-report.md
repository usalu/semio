# Native WGPU focus history

The pinned delta is in `bim-wgpu-focus.patch`. It adds an owner-scoped, bounded most-recent window history; reconciles it with live primary and spawned program rosters on dock synchronization and the existing focus convergence; and projects it into `ViewModel.recent_window_ids`. The owner is the plugin, program instance and app. The accompanying native owner test exercises recency, deduplication, the 64-item limit, owner isolation, close/reopen pruning and owner retirement.

The patch is staged for coordinated application with `bim-recent-native.patch`, which introduces the retained field. It has not been compiled or run. The required language-neutral vectors and third-party oracle are not included in this delta.

All eight patch hunks were checked against the current source text and their declared line counts. This checks applicability only, not Rust compilation or behavior.
