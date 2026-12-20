# Generation2d FinalBackings quote 1955120

## Root cause
`Generation2dInstanceOperationOwner` (editor `owner-and-io`) held two `FlowEvalSession` values inline (`eval_session`, `generation_session`). One session is about 977560 bytes, so the owner is about 1955120 bytes, which is exactly the quoted `release_bytes`. The owner lives in a mounted registry slot, so the FinalBackings quote is the whole slot size, above the 1 MiB `maximum_release_bytes` grant. generation3d keeps a single inline session (about 977 KB, under the grant), which is why it passes.

The same inline value is the stack overflow: disassembly of the test binary shows `Generation2dInstanceOperationOwner::new` with a 3.9 MB stack frame and `build_instance_operation_owner` with a 1.95 MB frame, which overflows the pinned 4 MiB `generation2d-window-camera-ownership-law` thread.

## Fix
Both sessions are now `Option<Box<FlowEvalSession>>` (file `owner-and-io/🦀️.rs` of the generation2d editor). No grant or law changed. The earlier envelope migration was unrelated.

## Method
Frame sizes found with `llvm-objdump` on the test objects (`sub sp, sp, #N, lsl #12`); a temporary framework debug print was removed again.

## Verification
See the final report for the test run state.
