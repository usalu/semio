# Stdio release configuration

The XLSX contribution explicitly declares its own release Vite entry. Its shared `🧩️common.ts` already constructs identical authored inputs for development and release, and sibling Flow wires the shared inputs to the framework release builder. Restored the missing XLSX `🏗️builder/🌐️vite/📦️release.ts` with that exact arrangement. The other authored variants declare existing Vite and browser entry paths; the neutral site test also checks declared site assets.

The existing site suite first reproduced the XLSX missing-file error, then passed all 44 tests after the restoration. Bun also imported the restored release config successfully. No release build or deployment was run.
