# Signed Native Candidate Admission Audit

The missing worker signer is already a pre-spawn admission refusal. `remote-operation/👷️worker/🟦️.ts:54` probes the worker signer and returns `not-ready` before producing the `run` decision. `remote-operation/🔌️client/🟦️.ts:42,94–98` includes `not-ready` among the retryable typed execution declines, so another selected candidate can be tried. The existing worker signer test covers refusal before spawning (`remote-operation/🧾️native-source/🧪️tests/🟦️.ts:32–35`).

The held-source identity check instead runs within the spawned operation: `📸️snapshot/🟦️.ts:754–762` invokes `beginHeldNativeV1`, whose initial mismatch throws (`remote-operation/🧾️native-source/📸️held/🟦️.ts:7–11`). The remote worker converts every nonzero child exit into the same generic `failed` fault (`remote-operation/👷️worker/🟦️.ts:80–85`); evidence validation failures also become a `failed` fault after execution (lines 86–94). The client returns terminal faults before successful native evidence and signature verification (`remote-operation/🔌️client/🟦️.ts:100–116`). The result type (`remote-operation/📐️policy/🟦️.ts:24–31`) has no signed refusal or phase evidence. Therefore a terminal failure cannot prove that the selected test did not execute, even when its text suggests a mismatch. Automatically trying another candidate would risk replaying an executed test and cannot meet the requested authentication condition.

No code change or remote execution was performed. A safe future design would require a separately defined, nonce- and request-bound, worker-signed admission receipt that can only be emitted before the selected operation starts, followed by client verification against the pinned worker identity and tests demonstrating that execution, evidence, and verifier faults never retry. The held-source identity must remain held through the accepted execution; moving the measurement into admission without that continuity is insufficient.

### December 4 live worker readiness

The live supervisors for Linux and Windows continued to wait before dispatch. The read-only detailed fleet report showed the only identified Linux worker, g1-m04, at tools stage 4 of 5, and the only identified Windows worker, g1-m05, with a stale dependencies stage 3 of 5. Fleet readers reported timeouts. The generic fleet-ready total cannot verify platform-specific workspace readiness. No eligible alternate was established.

The supervisor at `run-native-platform-acceptance.py:18–21` requires the exact platform, liveness `ready`, stage `workspace` and equality of stage index and stage count. It polls every 60 seconds before signing and dispatching any test. Linux currently fails the workspace stage check; Windows fails both liveness and stage checks. The local macOS runs cannot provide the requested platform signatures.

### Linux worker recovery evidence

The latest g1-m04 readiness heartbeat and process tree showed an active workspace-preparation collector. Its recorded partition check required 458,446 free inodes and found 204,385. The dependency generation, Cargo incremental and tool generation passes did not recover the shortfall. A prior signed collection dry-run for unit cache, overlays and leaked images reported zero bytes across those classes. The fleet collection receipt measures bytes and the readiness refusal measures inodes. The signed tools-setup operation installs tools and does not invoke the supervisor workspace stage. A second collection may overlap the existing recovery and does not establish a path to the missing inodes.

### Source of the learned Linux inode requirement

The readiness guard learned its 458,446 requirement from an interrupted tools stage. The published worker witness records 222,221 free inodes at baseline and 7,998 at interruption, against a 15,000 floor. The guard adds that floor to the drop and applies its 2× multiplier, so (222,221 − 7,998 + 15,000) × 2 = 458,446. This overrides the stage’s declared 150,000 floor. The prior stop establishes a real exhaustion risk. The device-wide measurement attributes neither the drop nor the multiplier to specific setup writes. A defensible change would measure inode use under a stage-owned volume or an exclusive reservation on the backing filesystem, and preserve the floor for concurrent writers.

### Windows readiness returned to reporting

The current fleet worker report marked g1-m05 working at dependencies stage 3 of 5, attempt 200, with a record age of 2 seconds and heartbeat age of 23 seconds. It had previously reported stale readiness. This is a fresh report during the same recorded attempt. The supervisor still requires a workspace-ready worker, and the fresh Windows and Linux records did not satisfy that filter.
