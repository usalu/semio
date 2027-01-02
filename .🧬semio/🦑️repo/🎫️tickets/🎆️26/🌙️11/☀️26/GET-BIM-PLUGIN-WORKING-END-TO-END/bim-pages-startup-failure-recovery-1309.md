# BIM Pages startup failure recovery

January 1, 2027, 13:09 UTC

The packaged [startup source](site/page-start.js) now exposes an accessible recovery panel when the editor import throws, stays pending, or finishes without mounting the editor within the existing 90-second startup budget. A single timer covers import and mounted readiness. The progress panel and pending readiness check are cleared when the editor is ready or fallback starts. The failure panel receives keyboard focus, uses English and German copies, offers an explicit reload and links to saved documents when the document worker controls the page. A late module failure is handled by the existing import race without starting a second import or automatically reloading the document.

The [language-neutral cases](site/page-start-failure.cases.json) cover rejected imports in controlled and volatile modes, language fallback and missing editor readiness. The [JSDOM regression](site/page-start-warmup.test.ts) also runs the emitted inline module with a stalled import and a controlled clock, and verifies the new UI and timer cleanup. Runs `20270101T130704177Z-92587-v2h79w` and `20270101T130803157Z-93659-9a6fgk` reproduced the failures. The final joined run `20270101T130846689Z-94501-ov9vgb` passed 104 tests and 725 assertions across 16 files, including actual compact finisher rehearsal, sealed packaging identity, the selected 145-path review and production promotion gates in fixture mode.

The updated startup SHA-256 is `56a0a96bc6224acdeb8315a6fc683040e608cfc106d682d49f363c28504e87a3`. Its dynamic packaged startup producer pin is `e3a2952e685bb625deed84439532b503df44eff0377ec7a45e24ce669765d5cd`. The active combined source review and native predecessor remained unchanged.

Live check `20270101T130905691Z-94994-6xtz85` verified native predecessor `20270101T115020337Z-989-twkiah`, Cargo waiter PID 87810 at workspace 3 of 9 and follower `20270101T130147202Z-86722-ou8x9q`. Run `20270101T130557945Z-91410-13t7tq` confirmed a clean Pages checkout. The actual native package and mounted browser acceptance remain pending.

The [typed recovery adoption and cleanup stage](bim-recovery-adoption-custody.md) passed 3 tests and 32 assertions in isolation. Real ownership and UI integration are still required. The [ordered view integration audit](aj-ordered-view-integration-1305.md) identifies held producer work, including recovery reopen authority. The additional GIS expiry fixture passed a staged Worker and SQLite comparison with 4 tests and 68 assertions. Both staged changes remain outside the selected release.
