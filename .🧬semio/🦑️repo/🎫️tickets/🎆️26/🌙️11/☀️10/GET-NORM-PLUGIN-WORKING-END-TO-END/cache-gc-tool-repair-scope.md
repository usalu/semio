# Cache collection tool repair scope

Post-collection verification and setup previously selected the entire tool table. A failed verification was also treated as evidence that tools were missing, which could start broad provisioning after an operational probe failure.

The post-collection route now selects only Cargo-home-owned tools, skips a missing Rust image and unrelated collection areas, stops follow-up after failed or cancelled collection, and repairs only when a pinned path is actually missing. A probe failure without a missing pin reports failure without provisioning; cancellation propagates through repair.

The focused tool-pins suite passed 17 tests and 81 assertions. Its language-neutral follow-up vectors are checked against SQLite as an independent oracle. The failed-probe regression failed before the change and passed afterward.
