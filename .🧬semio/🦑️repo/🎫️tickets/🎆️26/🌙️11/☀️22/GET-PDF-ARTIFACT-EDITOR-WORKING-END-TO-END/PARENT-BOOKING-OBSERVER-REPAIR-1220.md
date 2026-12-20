# Parent Booking Observer Repair

Native installer run `20261220T114000912Z-6621-9dwoqi` on cut `5e350019c858` failed with E0599 because the capacity command called nonexistent `CommandScope::parent_booking_authority`. A second same-named call existed in the retained Cargo release session. Both live call sites now use the already-authored `parent_booking_observer` method with their existing error propagation.

The gate's method checks live reservation custody and returns `Result<Option<ParentBookingObserver>, ScopeError>`; the Cargo consumer requires `io::Result<Option<ParentBookingObserver>>`. The borrowed observer rechecks ancestor identity, current ledger row, preemption, revision and complete physical booking. The existing scoped launch checks custody independently before configuration and again before child launch. The existing optional observer behavior remains unchanged. No authority, fallback, signing or reservation checks were changed.

Read-only peer source on g1-m14 and g1-m17 matched each other and showed the same mismatch: caller SHA-256 `d874e3279590c4b96ee15a5176816444f8880b917044125997be7b9dc35dc606`, child scope `0e4e02d6476b0499d0d9a67051fc6b664b533fe95516fec791d0daa869d41cdb`, Cargo grant `a9f21da8ecc24eb35a4723d34fd17961de7f952cdc5b9babafdcd6c7898b6093`. Existing scope tests exercise loss of custody, cancellation, and child launch; they were not run here to avoid a competing native compilation. No new behavior or schema was introduced. The corrected native code still requires a real compile.

Scoped `repo limits` reported 23 existing library stream-writing violations in the two files, none at either changed call. Blocker `g1-m12-974` remains open pending compile verification.
