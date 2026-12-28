# Native grid geometry and editor tool ownership

## Changes

- Added the missing native grid modules referenced by the retained UI. Fixed headers and scrolling columns meet at a single edge in both writing directions. Editable cell origins, row clips, pointer coordinates and keyboard movement account for fixed tracks. Drag selection belongs to a pointer, a table and a document revision. Keyboard navigation updates the anchor after focus succeeds. The router retires stale anchors.
- Passive reveal looks up the window, interaction domain and table before adjusting the viewport. It can request a column slice outside the materialized range. It does not fire another selection or take keyboard focus.
- Collaboration reads the active tool from the owning app instance. The React heartbeat subscribes to accepted tool changes, with separate registries per shell. The native heartbeat reads session state. Board and world utilities and a text window's edit mode no longer publish themselves as app tools. Window camera and pointer data stay local to the view being published.
- The plugin source event handler preserves an announced module URL on discovery and rebuild. Restored the missing shell context inputs and removed a duplicate selection intent declaration. The fixture verifies the event mapping. Full runtime installation remains unverified.
- Updated the worker contract checks to follow the current locale invalidation and pending raster owners.

## Evidence

- Chromium independently verified ten viewport.tsv cases using actual scrolling. grid-oracle.cjs retains the browser check. The Rust harness grid-laws.rs imports live modules by path.
- The presence test first failed on the missing register subscription. The plugin test first failed because the module URL was missing. Both passed after implementation. The focused Vitest run passed 331 tests in five files, with React act environment warnings. The keyboard suite passed 51 tests in nine files and the DOM suite passed 34 in six. editor-check.cjs also passed.
- Twenty Rust files parsed with no syntax errors. This does not establish type correctness or behavior. The Rust harness never reached compilation. The repository requested 3584 MB, more than the reported limit. The reduced 512 MB reservation was still waiting with negative headroom after five minutes. I cancelled both of my queued requests and reported the capacity issue. The native target planning request also timed out.
- Four of five worker-cell checks passed through Bun. The cache-location assertion requires the parent script provider environment. Direct script execution refused the missing parent. No provider values were fabricated.
- TypeScript checked 1,126 selected sources in a 7,861-file program. The eight remaining errors involve utilityGroups and repeatMerges in generated declarations. Framework generation previously timed out. No generated declarations were patched.

## Remaining scope

The repository-wide goal remains open. Run the native tests, generation and provider-backed worker tests when capacity permits. Check multi-selection reveal order in the native shell, including several active domains. Validate actual application layouts, app commands and window actions across all editors, host platforms and the devcontainer before claiming complete parity. Earlier findings are in document-ownership.md and the other reports in this ticket.
