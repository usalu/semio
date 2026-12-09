# Native Child Request Refusal

The selective run 20261208T220427735Z-45593-79kb3q failed at nx:storage-planning with Exact original parent child request required. Native storage mounted-child verification now requires a host-level sibling placement, while the NX parent journal retains committed former nested allocations under .cache/b/n/m/<hash>/native. Kernel hdiutil inventory confirms the following two images are mounted and their journal allocations committed:

- .cache/b/n/m/1a4bbf52523edd8f76e7c9e7becd01a4cbf9ae19/native/fixed.dmg
- .cache/b/n/m/1a4bbf52523edd8f76e7c4257fca1e0c28549d94/native/fixed.dmg

The sibling predicate rejects both directories. The cleanup command scans mounted descendants, invokes readNativeStorageMountedChildV1, and propagates this refusal. The same refusal also covers other identity checks; the failing log does not identify which mount was processed first.

This is an owner transition mismatch: existing physically mounted, journal-funded nested children cannot be verified under the new sibling-only placement. Proper resolution needs authenticated original child custody and ordinary retirement by the responsible owner, or a formally designed state transition that retains equivalent proof. No supported authority for retirement of these former-layout children was established in this read-only investigation. Do not remove journal entries, detach mounts manually, or suppress the refusal.

The official semio build backend uses its own prepareStorage rather than the Nx nx:storage-planning entry point, and carries the orchestration task environment into semioLocalExecutorV1. It is a plausible supported alternate graph backend; downstream tasks may still require storage and no overlapping build was started to validate it.
