# Installation Layout Import Audit

The installation verification module reads machine-state/🧬️schema/📍️install-layout.json, which is absent. A bounded search found no file of that name under the process or MCP trees, and no other consumer of its windowsExecutableSuffix field. The machine-state schema that exists describes machine cache-state placement, not user installation.

The MCP installation Protocol already owns unixDirectory, windowsDirectory, windowsPublicDirectory and unixReceiptDirectory. The native Rust dispatcher uses that policy for those paths and its Platform::filename returns repo on Unix and repo.exe on Windows. The clean repair is to make the verification module consume the MCP installation protocol and place or derive the executable naming contract from the authoritative installation policy, with cross-platform fixtures. Creating a duplicate machine-state file would split ownership.

At inspection the verification file and machine-state schema had matching replication ctimes at 23:48 UTC, over two hours earlier; this is not proof that no peer is editing. The claim reader returned no claims but reported 577 pending, so its empty result is inconclusive. No product file was edited.

## Repair

Verification now reads the existing MCP installation Protocol for directories and follows the native dispatcher naming of repo and repo.exe. A new focused test failed on the original missing import, then passed all three platform fixtures against a SQLite oracle (one test, nine assertions). The absent machine-state layout file was not created.
