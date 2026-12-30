# Draw update notice ownership

The launcher previously accepted progress from any service worker while an install was active. A delayed message from a replaced worker could replace the progress count, and its redundant transition could dismiss a notice that belonged to another worker. A stale refusal could offer the wrong reload action, and a delayed save request could run against the current editor.

Update progress and cancellation now bind to the current installing worker. Reload, refusal and save preparation bind to the current waiting worker. A superseded worker can clear only a notice that it still owns. Notices from the active controller, including an independently reported stale release, remain visible when an unrelated worker becomes redundant.

A language-neutral sequence and a JSDOM event model force old and new messages to interleave. Before the fix, the old worker overwrote the current progress with 7 instead of 1. The updated boot and offline suites passed 56 tests. The controlled Vite release staged, passed independent inventory checks, promoted by receipt digest to a temporary directory, and passed installed-byte verification.

The release browser suite now has a [two-tab handover journey](draw-two-tab-release-journey-dec30.md). Its refusal and release-version checks passed with controlled inputs. The official Draw WASM and frontend producers remain in memory admission, so the positive browser run and production Pages installation are pending.
