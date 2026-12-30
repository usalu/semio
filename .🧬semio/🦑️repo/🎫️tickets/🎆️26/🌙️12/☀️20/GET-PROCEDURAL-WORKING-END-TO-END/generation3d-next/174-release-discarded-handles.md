# ♻️ 174: a discarded call gives its handles back

- `Operator::evaluate_held` / `release_held` (neural model, default: nothing held); brep answers with the live-handle difference of the call and disposes through `dispose_geometry` (handles retained by another authority stay).
- `DirectJob`: releases on close of an unpublished answer (cancel, failed receipt) and at once on a failed call; publication clears the list. Stepped and certified routes already release; `Staged::evaluate` now also releases when the answer cannot be converted.
- Law: `a_discarded_whole_call_releases_the_handles_it_created` (brep `direct-route`): live handles only; memory is not measured.
- Not compiled or run; `apply-all.sh --check` only.
