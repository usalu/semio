# Warm component run ownership

Warm generation creation now writes the owner record immediately. After the consumer, owned children, active input continuations, compilation scopes and driver disposal have settled, the driver marks the run ended and removes work, logs and other scratch while preserving the report folder and owner record. If disposal/cleanup fails, the driver leaves the owner live rather than publishing an unsafe ended state. Staged outcome entries are component identifiers, and observation files remain in the preserved report folder.

The active ownerless `wq2vCiy` demonstrates that missing ownership cannot prove a process is gone; a current run can be older than the stale threshold while deeper work continues without changing shallow mtimes. Stale collection now preserves all unknown ownership, including foreign hosts, and trims only proven settled runs. Earlier fixture names exceeded the real six-character suffix policy and were corrected. Cancellation is checked even when no candidates exist.

The focused storage ladder and run-owner suites pass 21 tests with SQLite as an independent neutral-case oracle. Bun parsed the changed driver. The isolated success/failure driver suites require an issued invocation: direct Bun correctly refused, and the repository test-file request stayed in ingress for several minutes without a verdict and was cancelled. The newly authored consumer-lifetime test uses the actual bounded `consume` API rather than the removed `retainRun` option. No production run was restarted or cleaned by this change.

Changed files:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧹️stale-runs/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/reclaim-ladder.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/reclaim-ladder.test.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️run-owner/🧪️tests/🏃️driver/🟦️.ts`
