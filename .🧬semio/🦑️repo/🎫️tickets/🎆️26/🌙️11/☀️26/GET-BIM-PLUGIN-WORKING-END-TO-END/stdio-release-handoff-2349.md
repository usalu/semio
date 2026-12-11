# BIM Stdio Verified Release Handoff

The old release `3c63c3f5…` was observed as the actual Cargo frontend and refused the capacity contract for both registered Stdio targets in `20261209T233131073Z-45090-fbu1cy`. Neither case group executed. The registered-surface remote fallback had returned the file twice without executing it before local admission.

The single next attempt is armed as `20261209T234850147Z-70938-5pkhgv`. It waits for the active repo generation to change, checks the release source receipt and repository origin, compares the capacity schema and build policy with live, verifies the physical frontend digest against its installed pair, and checks that the binary contains both exact source documents. It then invokes the ordinary managed test-file entry for the four registered surfaces and two IFC composition cases, with one job and Cargo incremental disabled. Nested reinstall is scoped off for this invocation while the verified readiness installation is active, so a failed ingress cannot start another redundant recovery.

The readiness installer is compiling the current capacity schema and build policy from sealed source `7507463f05fb…`. One stale auto-installer from the finished retry entered the capacity queue with its working directory still in the retired source snapshot. It was explicitly identified by process group, test source path and refusal receipt and interrupted before any Cargo build. The separate readiness compiler was verified active. This leaves the ordinary browser and Stdio queues under Warden admission.

[Previous Stdio receipts](stdio-registered-run-20261209.md) · [Browser retry state](bim-cache-miss-retry-2345.md)
