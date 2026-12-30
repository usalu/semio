# Member replay audit

Member open creates `MemberHistoryReceiving` over the verified range `[0, verified_end)` and moves its decoded `HistoryLog` into retained hydration only once receiving reports ready and terminal empty. Without a head, replay starts from the shared genesis snapshot; the hydration folds, replays and settles the history. This does not claim that a recovered torn tail beyond the verified range is accepted.

The mounted `semio-os-store-sync-tests-2::supersede_replay_tests::a_member_document_with_supersessions_hydrates_to_its_superseded_state` law covers no-head retained hydration and compares state, supersessions, inverses, outcomes and canonical revision against independently parsed `.pack`/`.spr`. It does not drive the `InitialMemberStoreOpen` operation itself. It was not run: the capacity ledger reported negative spare memory and the hard disk watermark.

The native source reader preflight on composition read 11 crates with zero refusals. It checks paths and source bounds, not Rust name or type resolution. This scoped manual API inspection found no new concrete production missing symbol; the previously noted unmounted head-offer test still targets a nonexistent helper. A successful descriptor compile remains necessary.
