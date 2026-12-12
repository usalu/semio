# Stdio Captured Schema Read Inventory

The Stdio replay `20261210T153352345Z-56100-4do70i` stopped before running the Rust target. Its loader rejected the MCP installation verification module’s read of `🏠️machine-state/🧬️schema/📍️install-layout.json`. The promoted implementation closure `c0c9016be45b6e9160420a9cea152fc43e2553db1cfd3fa23bf5c60b486542bd`, whose captured verification module contains that failing read, holds 3,670 files. The current live verification module has since been changed by the parent.

A bounded scan of that closure for `readFileSync(new URL(<literal schema JSON path>, import.meta.url))` resolved each matched path against its owning source directory. The sole absent schema was the installation-layout target above. This scan does not identify every computed expression or prove reachability.

The most relevant explicitly computed candidates checked separately were present in that closure: the three `📤️arguments/🟨️.mjs` Nx task-authority schemas (`🔣️executor.json`, `📥️native-caller.json`, `📥️source.json`), and the graph authority schemas used by the literal `graphDeclarationV1` calls for publication, authority, base graph, lean graph and observation reuse. The Nx schemas are in the owner’s sibling schema folder and are captured despite their computed filenames. The graph authority may read these schemas during later routing, but their presence means the original uncaptured-schema refusal is not predicted for those targets in this closure.

This inventory is static and bounded to the named promoted closure and the listed expressions. Conditional computed reads outside the examined patterns, the live implementation after concurrent changes, and later Cargo execution remain unproved. No process or build was launched for this inventory.
