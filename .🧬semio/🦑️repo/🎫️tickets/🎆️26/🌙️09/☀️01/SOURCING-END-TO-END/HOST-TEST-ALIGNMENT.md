# Host Test Alignment

The focused Host test initially reported 29 passing tests and one failing test because it expected the old phase control in the live source origin. The development-state ordering assertion also searched for an obsolete reader call and could pass when the search returned -1.

The assertions now require the producer, published reader, origin recheck, and Host storage in order; the producer and live origin share the contained attempt control, the reader receives its issued phase, and the recheck and Host receive the reader control. The explicit held snapshot path validates the managed root before and after the hold. The producer's captured owner must match the declared owner.

The repository test-file wrapper encountered an unrelated shared-tree missing `stageJsonV1` export. The direct Bun rerun is subject to machine capacity admission.


## Post-edit verification

A bounded managed Bun invocation ran this suite together with `snapshot-host.test.ts`. All 31 tests and 299 assertions passed. The full Hub and browser builds remain independently active.
