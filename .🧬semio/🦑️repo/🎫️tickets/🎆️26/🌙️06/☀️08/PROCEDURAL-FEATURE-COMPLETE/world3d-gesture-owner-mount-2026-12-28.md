# World3d gesture owner mount

The live World3dHost rendered GestureBarV1 without its required owner. The bar uses that value as a WeakMap key, causing the real React mount to throw. The same caller and callee are present in sealed release 86ea9d99a467; that release was not modified. The fix passes core.gestureOwner, the identity already returned by useWorldSceneLanes and used by the pointer and touch-selection lanes; Canvas2d uses its corresponding owner.

The language-neutral read-only-nudge.json cases were validated by Ajv, and the expected editable translation by three.js Vector3. The mounted owner test uses ShellScopeProvider and the real host, gesture bar, and input dispatch, with the established jsdom/R3F graphics substitutions. Before the fix both cases failed on WeakMap keys (20261228T203818069Z-5497-8i1tgp); after it both passed (20261228T204043859Z-26069-a84fio). The initially suspected passive mutation did not reproduce: the existing dispatch owner refuses it. No read-only behavior was changed.

An exploratory full component run with the ticket runner passed 11 and failed 37 (20261228T204140126Z-31437-kisl65): failures include unprovided fitRef, missing ShellScopeProvider, and independent assertions. The focused result does not establish that suite as green. The real browser/3D guest, WebGL painting and actual cross-window touch owner remain unverified. No browser, native compilation, sealed source or release artifacts were changed.

Focused command: set WORLD_TEST_PATTERN to read-only nudge and run repo tools exec --light bun -- on world-readonly-nudge-vitest.ts in this ticket.
