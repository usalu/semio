# Stdio Registration Frozen Lifetime Failure

The active registration Cargo PID 52829 exited after Rust reported `E0261` at `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs:190`: the `recover_original_effect` callback referenced undeclared lifetime `'decode`. Cargo reported `semio-framework-value-native-decoding` could not compile. The outer repository owner remained alive in its disk-recovery and scheduling path; no outer terminal, replacement Cargo or named registration test result was observed in this sample. The earlier descriptor proof remains a separate passed gate.

The frozen registration snapshot has SHA-256 `2f38e216438afc86d4f4e26023ff695bc67fdd3afdef227c1cd229b2668ffd20` for that file and an anonymous lifetime in the enclosing implementation. The concurrently changed live file has SHA-256 `92bc8b8f801e63cc7846a60cd9b2b41148a312d6716779bde684f7119b944dbd` and names the enclosing `'decode` lifetime, matching the underlying decode-control method's lifetime parameter. The pinned Rust parser accepts the live file; this is syntax evidence only, not a successful typecheck or registration result. The active frozen owner cannot read the live fix. No owner was signaled and no duplicate build was started.

## Registration-only recovery armed

The frozen failing decoder input has SHA-256 `2f38e216438afc86d4f4e26023ff695bc67fdd3afdef227c1cd229b2668ffd20` and is bound to the exact observed registration snapshot `79f73f34537c…`. The current decoder input SHA-256 is `92bc8b8f801e63cc7846a60cd9b2b41148a312d6716779bde684f7119b944dbd`.

Recovery owner PID 24913 through Repo wrapper 24867 waits for original registration owner 63447 and wrapper 63407. It requires the exact recorded owner and command, a unique positive outer Cargo failure with the native decoder E0261, the bound failure input, and that exact corrected live input. It then acquires one exclusive claim and uses the ordinary Stdio integration runner for its three registration laws. Descriptor generation is already verified for its separate earlier snapshot and is not part of this retry. Three focused tests passed, including an exact mocked retry with a second exclusive claim refused. All seven neutral cases passed the schema and independent SQLite check. The claim and new compiler directory were absent when the waiting owner was verified alive.

The older Wasm snapshot has a different decoder file digest, and its own stream already contains decoder artifacts. The native registration error does not establish a Wasm failure.

The remaining native outer job was still listed as running in the scheduler. Its compiler child was gone and its remaining child was an owned cache collector. The warden reported suspending outer PID 22782; no outer Cargo terminal or second compiler had been established at that sample. The recovery owner was live and still waiting for the original processes. No collector, compiler or test was force-restarted.

## Corrected registration started

The retired outer wrapper returned the actual Cargo failure 101 on `79f73f34537c…`, preserving E0261 and the absence of registration verdicts. The existing recovery owner acquired its one claim and dispatched only the normal `registered_surfaces` test command. The new held snapshot is `sha256:98f52db23ad9de1b669823ff394093ac4b2e433d25937a8dd87d6074ddc68e38`. Its independent source receipt SHA-256 is `9ea1d8537296ca42392b805df95717d344d758386c980d02d60dcb7f8ddfd4bb`. The held decoder SHA-256 matches the corrected live hash from the recovery admission. This is a new source capture and registration run, with no named pass yet and no repeated descriptor test.

After source capture, the corrected owner entered ordinary Cargo orchestration admission. Its live wait was for a 1,536 MiB reservation behind the existing final Wasm unit growth request and other host work. Neither the predecessor process nor a duplicate registration retry was present.
