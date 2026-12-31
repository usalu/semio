# 💽️ A git pack of 9.3 GiB fills the workers' disks, 30 December 2026

State 19:30. "Inferred" is marked, all else measured.

- The hub tidied its git packs into one (`semio-consolidated`, 16:49 to 17:45) and its sync sent it to all machines at 18:12: `pack-917a03c9…`, 9.27 GiB.
- Workers with it hold 26.6 to 26.8 GiB of packs (m08, m11, m14, m16, m17, m22), the others 17.3 to 17.5. m06 was copying at 19:20. m02 and m20 refuse it (`no-room`: about 4.3 GiB must stay free after it). m07, m18, m15 and m21 have room for it by that rule; m07 would be left with about 5 GiB.
- g1-m16: 16.9 GiB free at 18:15, 2.4 at 19:13; 126 files refused.
- **The old packs do not go away:** the hub has published no deletion since 28 December, 23:01. 299 deletions are paused there (reason "share"). Inferred: the removal of the old packs waits behind them.
- Not to be done: delete the new pack or publish its deletion (the hub has only this one), `repo replica confirm` (approves everything paused at once), free disk on m02 or m20 without thinking of the pack.
- For the user: the paused deletions, in groups, after a full list; question 14, git objects out of the sync.
