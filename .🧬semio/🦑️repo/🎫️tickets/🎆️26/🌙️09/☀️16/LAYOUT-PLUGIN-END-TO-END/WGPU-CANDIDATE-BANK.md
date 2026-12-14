# WGPU Candidate Bank

The checkpoint now retains its initial witness alongside the advanced witness, so a candidate can reject a page verified against a different ordered history even when its resource and frontier match. CandidateBank owns PagedList<PagedBytes> under existing ControlledRetirement, admits list backing before the page transfer, checks frontier, original witness, completion and checked extent before taking, and retains denied pages at the checkpoint. A verified page moves without copying payload. Only a terminal witness permits borrowed page access; cancellation hides pages and delegates nested release to controlled retirement. No active receiver or WGPU runtime path was changed.

Neutral sequence cases cover ordered, stale, out-of-order, duplicate and cancelled transitions. The isolated native test drives two actual WindowResource checkpoints, denial, stale frontier, duplicate initial witness, page pointer identity across transfer, full byte equality and funded retirement. The fixture sequence oracle passed in Node (run 20261212T151247705Z-77629-wzk3m4); rustfmt parsed both Rust owners (run 20261212T151247705Z-77628-0j0rl9). Native compilation and execution remain unverified; the fixture's other sequence cases are not all driven through the native bank test.

Further integration requires a resumable cross-page reader, all-lanes atomic publication, actual resource receiver handoff and independent focused native testing of grant currencies, cancellation and nested retirement.

## Work and UTF-8 Audit

The original candidate move used raw push_reserved with a one-unit work charge and a hand-written depth quote, omitting PagedList path traversal and placement currencies. The bank now selects push_reserved_source_demand and push_reserved_source_work_demand, exposes append_work_demand, and performs the donor transfer through push_reserved_effect under the original nested effect. The bank metadata commit has its own admitted work and copy allowance. Underfunded depth or work leaves the checkpoint owning the page. Reservation continues through the list's funded reserve owner.

The native regression now checks one-unit-short work and depth refusal after reservation, then verifies a multi-byte UTF-8 scalar deliberately split across physical byte pages; the collected authenticated bytes remain valid UTF-8. Individual borrowed spans are not guaranteed UTF-8 boundaries: a future reader must carry incomplete scalars between spans. Rustfmt parsed the bank file (run 20261212T153300809Z-84979-crf29q). Native compilation and execution remain pending; no claim is made that the test passed.

## Focused Native Route

The checkpoint is included as resource::paged_checkpoint in semio-ui-wgpu-engine-surface, whose manifest is 🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/📦️packages/🦀️rust/Cargo.toml. Its dev dependency enables the value testkit. The exact focused test command is:

    SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-ui-wgpu-engine-surface --lib resource::paged_checkpoint::bank::tests::verified_pages_move_without_copy_and_retire -- --exact

Live API inspection confirmed the PagedList and ControlledRetirement exports and the effect fixture signature used by the bank test. Rustfmt previously parsed the bank, but compilation and test execution were not run during the signed build. No additional bank source edit was necessary during this audit.

## Verified Segment Transfer

CandidateBank now binds the WindowResource descriptor explicitly and provides a funded move into a vacant VerifiedSegment slot. Transfer checks completed ordered witness, exact frontier/resource/extent, untouched original custody and slot vacancy before the grant and Work check. It uses ControlledRetirement::take_original and retains that original PagedList in the destination controlled owner; page payloads are never copied. Refusal leaves donor and output untouched. The recipient exposes identity, witness and borrowed pages and must close under controlled retirement after cancellation. A parent paged-list bank can subsequently use the existing push_reserved_effect when its own slot is admitted.

Neutral fixture adds incomplete, stale, occupied, denied and accepted transfer laws. The native test checks incomplete/stale/resource/occupied refusals, zero grant/work, pointer identity, exact admission and funded recipient retirement; it remains uncompiled and unrun. Node fixture oracle passed run 20261212T154359846Z-92118-tp1n80; rustfmt parsed bank source in run 20261212T154359846Z-92117-6s333a. No runtime receiver integration.
