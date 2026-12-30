# Fresh Store membership before group unload

Browser WGPU now starts a cancellable Store group observation when unloading an unscoped group on a Store-enabled deployment. The Shell gives the user operation priority over automatic Store preparation and keeps the previous published state while the observation runs off the frame turn. A result can retire plugins only while its operation still owns the resolving state. The Shell accepts and synchronizes the roster before selecting members and immediately hands the exact resident and dormant IDs to the Worker.

Static deployments and Hub-scoped groups use their existing authorities. An unavailable, cancelled, or superseded Store observation refuses retirement before any owner is withdrawn. Verified metadata and admitted resident manifests determine the selection. A Store owner whose metadata could not be verified and which has no resident manifest stays ineligible for automatic mounting at that observation.

The shared native and Browser WGPU retirement planner now follows required dependencies through dormant catalogue entries. Resident manifests take precedence over catalogue entries, and only protected or outside residents seed the retained dependency closure. An unrelated dormant consumer cannot hold a resident in memory.

## Verification

- Seven language-neutral source-selection cases passed against SQLite. The production Rust sources parsed and the test checked detached observation, operation ownership, cancellation, and publication order. Receipt `20261227T124416988Z-12210-5d4kbh`.
- Eight independent dependency cases passed against SQLite, including a retained path through an outside dormant owner, precedence of the resident graph, and an unrelated dormant consumer. Receipt `20261227T124616746Z-25455-9ej3zh`.
- The emitted Worker Chromium fixture read verified Store groups, introduced a newly tagged dormant package, synchronized the newer roster, and unloaded the resident and both dormant members in one receipt. A subsequent automatic activation of the new package was refused. Receipt `20261227T124416992Z-12208-6tdh8w`, Worker SHA-256 `ba373f68a1a429d327682ba57732e3a57179b52459bc1cd2958386814e00d3d5`. It exercised the real Store producer and Worker without mounting the compiled Rust Shell or executing a guest.

The chosen boundary is a verified Store snapshot. An external write after that read and still invisible to the Worker remains outside the operation. Current settings express a one-time group action with per-plugin session suppression. A persistent preference for all future members would be a different feature. See the [preselection audit](wgpu-unload-store-preselection.md).

Managed Rust and Wasm compilation, current descriptor publication, and full mounted Play and Hub verification remain queued.
