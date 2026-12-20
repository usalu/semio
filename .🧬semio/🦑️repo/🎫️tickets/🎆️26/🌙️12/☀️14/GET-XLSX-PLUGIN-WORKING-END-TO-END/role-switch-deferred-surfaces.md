# Role Switch Deferred Surfaces

The live viewer switch requested three surfaces. The first activation turn published the table and reported two deferred requests. A supplemental lifecycle acknowledgement returned idle without a deferred count; settlement incorrectly replaced the activation's two pending requests with zero and faulted on the missing tree and history surfaces. A separate refresh exhibited the same pattern.

Settlement now changes the deferred count for supplemental turns only when they explicitly report one. A regression using the existing language-neutral debt fixture reproduced the exact missing-surface diagnostic before the fix (Repo run `20261220T090301766Z-65947-qqdqym`), then passed along with both pre-existing debt cases (run `20261220T090317985Z-66664-91dznp`, 3 tests). The real browser role switch remains to be verified by the coordinator.

The catalog archive test now compares the decoder's actual zero-copy `Uint8Array` byte views against typed fixture bytes; the complete admission suite passed 3 tests and 25 assertions (run `20261220T090119641Z-61048-7jkln5`).
