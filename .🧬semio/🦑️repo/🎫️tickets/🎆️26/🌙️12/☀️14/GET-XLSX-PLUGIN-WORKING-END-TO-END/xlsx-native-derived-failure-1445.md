# Native clipboard suites reached derived replay

The managed run `20261229T142217906Z-95113-5u0jky` captured `3367d44b34a4`. Its source readback verified the prior Store backbone corrections. Both clipboard targets then reached the derived replay crate, which failed before any clipboard test ran. This is the exact current build evidence from the frozen source.

```text
error[E0432]: unresolved imports `replay_probe::TransitionCandidateResult`, `replay_probe::TransitionReplayCandidate`
  --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/../../🦀️.rs:54:24
   |
54 | pub use replay_probe::{TransitionCandidateResult, TransitionReplayCandidate};
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^^^^^^ no `TransitionReplayCandidate` in `replay_probe`
   |                        |
   |                        no `TransitionCandidateResult` in `replay_probe`

error[E0425]: cannot find value `EDIT_MAXIMUM_BYTES` in module `semio_os_spr::ids`
  --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/../../🔏️replay-probe/🦀️.rs:79:78
   |
79 |         if incoming.diff.payload.retained_bytes().len() > semio_os_spr::ids::EDIT_MAXIMUM_BYTES {
   |                                                                              ^^^^^^^^^^^^^^^^^^ not found in `semio_os_spr::ids`

error[E0425]: cannot find value `EDIT_MAXIMUM_BYTES` in module `semio_os_spr::ids`

error[E0425]: cannot find value `EDIT_MAXIMUM_BYTES` in module `semio_os_spr::ids`
   --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/../../🔏️replay-probe/🦀️.rs:248:54
    |
248 |                     let maximum = semio_os_spr::ids::EDIT_MAXIMUM_BYTES;
    |                                                      ^^^^^^^^^^^^^^^^^^ not found in `semio_os_spr::ids`

warning: unnecessary qualification
```
