# Retirement history branch rebase — 19:32

`retirement-history-branch.test.ts` now selects the exact transfer review from `bim-deferred-renderer.json`, verifies the expected reviewed report name and all four pinned full digests, verifies the live before bytes and report bytes, reconstructs the uniquely applicable diff in memory, and checks the full proposed digest `82f6e12f408998f385a4e15fbde28f8571e05364877284d399e1cdadd3ecbfca`. Existing imported dependency digest checks remain in force.

Six tests passed (24 assertions), receipt `20261229T193158381Z-45304-x5xxl8`; the independent Python decision table agreed on all six neutral cases, receipt `20261229T193158374Z-45303-hwowkh`. This executes extracted actual proposed functions and pinned live helpers with synthetic ports; it does not establish mounted or real-browser behavior.

The six source descriptors `🗑️generated/ad/01..06/stage.json` contain no `DocumentLibrary` path (receipt `20261229T193213070Z-46846-e56wl0`). At the check, the unstaged live DocumentLibrary TSX was `d7cfb02d514a0522bbe9964ea0ba3401a8875a2c4375fe866f7d9617f3e6593e` and its localized schema was `f68930970454646590a3153be870beee65b793d71af5b72dde3fc5699d8012ca` (receipt `20261229T193206749Z-46128-p48ztm`). The prior named-locator fixture reads these live files directly; no historical hash was recorded at that earlier test, so equality to that earlier instant is not independently established. Recheck live sources when acceptance runs.

No product source, stage, Pages, build, or browser was modified or run.
