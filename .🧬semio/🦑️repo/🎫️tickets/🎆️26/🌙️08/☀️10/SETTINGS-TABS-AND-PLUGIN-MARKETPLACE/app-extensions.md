# App extension panels

The React and native wgpu app docks omit Marketplace. Both build the Extensions panel from extension records whose declared host matches the active app’s plugin ID. An empty match omits the panel from the dock. Matching extensions retain their enable and disable actions. The panel is labeled “Extensions” in English and “Erweiterungen” in German.

The shared regression fixture switches between two hosts and an unrelated host. It specifies the exact rows each may expose. Both focused panel tests and all 17 existing React settings and marketplace tests passed. Targeted type-checking passed for all seven changed TypeScript files.

The native regression test was added to the wgpu shell suite. Its cold dependency build was interrupted under shared-machine memory pressure before the test ran.
