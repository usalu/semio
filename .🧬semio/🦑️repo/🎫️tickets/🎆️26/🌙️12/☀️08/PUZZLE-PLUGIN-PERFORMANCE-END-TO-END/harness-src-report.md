# harness-src report

## Result: not fixed. The law still fails. No source file was edited.

## Diagnosis (from reading code; not yet confirmed by a run)
- The error comes from `OriginalSourceOwner::prepare_dispatch` in `🌱️value/🧬️retained-clone/⚙️engine/🔗️source-owner/🦀️.rs`.
  It fires when the projection selection is `Drive` and the call is not (`Unique` mode with no pending action).
- In `Original` mode, `prepare_into` therefore always refuses once the projection frame is in its Drive phase.
  The caller must instead check `projection_drive_required_for(mode)` and drive the frame itself:
  `projection_frame(effect)`, then `frame.context()`, then `frame.authority().drive(..)`, then `transfer_reply` and `finish`.
- Production drivers that do this are `🔗️source-hold/🦀️.rs` (`drive`) and `🧬️retained-clone/📦️original-slot/🦀️.rs`.
  The test drivers that do it are `PostFixture::prepare_once` (`📽️projection/👁️post/🧪️testing/🦀️.rs`) and `owner.rs` (`Op::Drive`).
- The only `OriginalSourceOwner` inside the sequence is `OriginalPostRead` (`candidate_read` and `previous`).
  `🔺️diff/🪢️sequence/🦀️.rs` calls `candidate_read.prepare_into(Original..)` (route 20, phase 6) and `previous.prepare_into(Original)` (route 21, phase 3).
  Nothing in the sequence ever checks `projection_drive_required` or drives the frame.
  After capture, the first Original-mode prepare of a multi-diff sequence hits the Drive phase and is refused.
- That drive happens inside the sequence's own effect turn, on private fields. A harness or test driver (`Harness`, `drive_reply`) cannot supply it, so no harness-side source driver can make the law pass.
- This is a defect in the sequence (production code in the retained crate), not in the engine.

## Proposed fix (outside the allowed scope, so not applied)
In `🪢️sequence/🦀️.rs`:
- Add resident `OriginalEffectAction` and reply slots for the drive.
- In routes 20 and 21, when `projection_drive_required(mode)` is true, drive the frame as `source-hold` does instead of calling `prepare_into`.
- Make the close and recover ladders and `terminal_is_empty` account for a pending drive action.

## Open check
I started `native-tests.sh` for the sequence's own integration target `retained_diff_sequence`, to see whether multi-edit sequences pass with plain `drive_reply`.
- If they do, the theory above is wrong and the difference lies in the diff test's `Projection` type.
- Log: `T/🗑️generated/harness-src/seq.log` (lane dir `t-retained2d-5`). It was still building at handback. Delete the log at ticket close.
