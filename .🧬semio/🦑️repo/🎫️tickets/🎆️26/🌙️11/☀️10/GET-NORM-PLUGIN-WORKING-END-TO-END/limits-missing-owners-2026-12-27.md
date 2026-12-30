# Missing limits owners — 2026-12-27

The eager limits owner imports missing `🔗️references/🟦️.ts` and `⚖️judge/🟦️.ts`. The designated retained cut `e03366e3b875` predates the reference checker and baseline judging feature; it has neither the files nor their exported functions embedded in its limits owner. The other four retained cuts checked also lack the files. Authorized read-only mesh reads on g1-m14 and g1-m18 returned missing for both paths (run IDs 20261227T033931711Z-89424-u6sehu and 20261227T033931711Z-89425-qvy014).

The current caller expects a reference graph returning findings and unread dependants, plus baseline reads and comparison against folder and journal states. Its gate can downgrade inherited findings, so inventing incomplete replacements risks misclassifying violations. Exact owner source or an independently specified and tested implementation is needed. No limits source was changed; the requested eager import and laws cannot pass while the owners are missing.

The live loader also reported a separate missing `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🕳️loss/🟦️.ts` owner.

## Follow-up

Both authored owners arrived; eager import passed in run 20261227T034213032Z-91897-ox0z4w. The existing threshold law passed with its Python oracle (run 20261227T034245105Z-92552-0vnqmo, 1 test, 19 assertions). No direct reference or judge tests were found in the library test tree.

The later missing received Nx pool owner was added with exact bound-path equality and an existing directory requirement, without creating a pool. Its existing received-root suite passed with the added neutral fixture and AJV schema (run 20261227T034352646Z-95302-cqhjqq, 2 tests, 10 assertions).
