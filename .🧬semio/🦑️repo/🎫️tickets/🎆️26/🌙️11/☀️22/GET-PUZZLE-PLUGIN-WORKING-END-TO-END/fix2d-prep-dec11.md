# 2D prep and mutation failures (Dec 11), partial

Status: two causes fixed statically; the rest were NOT diagnosed because the test run (`🗑️generated/p2d-1.log`, typed-json) sat in `repo capacity run` for 65 min ("not enough free memory", need 4000 MB, other sessions' puzzle-js:test held ~7 GB) and was killed by PID.

## Fixed (not yet compiled or run)
1. `flag_preparation::inverse::tests::the_prepared_family_inverse_sums_to_the_negative_diff` (the "missing fixture" error): the test's `vector!` paths still used the pre-regrouping layout. Fixtures live under `🟢️node/`, `〰️edge/`, `🌍️region/` (all 12 before/mutation files verified present). Prefixed the 12 `vector!` kinds. File: `🧬️schema/🧬️mutations/🚩️flag/🎮️prepare/↩️inverse/🧪️tests/🦀️.rs`. Not from the diff split.
2. `text_preparation::messages::tests::...` (`std::ptr::eq(source.target(0)...)`): `ptr::eq` on `&dyn Utf8Text` compares vtable addresses too, which differ per codegen unit. Replaced by `std::ptr::addr_eq` (data address) and removed the unused `Utf8Text` import. File: `🧬️mutations/🔤️text/🎮️prepare/📨️messages/🧪️tests/🦀️.rs`.

## Open, with leads
- typed-json (`puzzle2d_typed_mutation_fixture_and_refusal_law`, `concrete_kinds_round_trip_through_the_central_applier`) and `canonical_fields` ("fixture admission recovery retains its original custody"): panic in `🧪️tests/🔗️source-custody` `drain`: close quote release 4787-4790 B > 4096 for the snapshot source. Another session is mid-landing `#[retire_owned(cold_ceiling = 4096)]` (records `Puzzle2dNode/Edge/KindCatalogs/Meta`, derive, `retirement_cold_ceiling`, PagedList cold quote filter); the Dec 9-10 log predates it, so re-run first.
- flag/text cursor size (`Puzzle2dFlagInverseCursor`, `Puzzle2dTextCandidateCursor` > 4096) and "native flag plan not completed" / "assertion failed: completed" / connect-edge `complete` / text plan: likely the same in-flight retained-clone framework edits (box engine selection, record-cursor, `Option` engine); needs a compile with a size print to see which field (`Option<Puzzle2dMutation>`, `ControlledRetirement<Puzzle2dMutation>`, `PagedList` close) to box.
- Split check: diff re-export edits (`schema::diff` from `semio-s-artifact-puzzle-2d-diff`) are consistent in mutations/text-inverse/connect-handles mirrors; no failure attributed to the split.
