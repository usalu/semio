# Refresh Poll Fairness

The refresh-poll fixture was absent from the live tree and Git index. Refresh admission used the default Interactive lane, while its inner turn used UserVisible; a queued poll could therefore be overtaken by a requeued refresh. Refresh admission now uses UserVisible, sharing FIFO with UserVisible polling while Interactive input retains priority.

The language-neutral fixture records arrival order, lane priority, and expected dispatch. The focused Bun test checks scheduler behavior and independently checks the fixture against lodash stable sort. Nine tests passed. The managed Windows build was not rerun as part of this focused repair.

The scoped strict renderer typecheck exposed a pending timer count being passed directly where the renderer request drive expects a boolean predicate. The request entry now checks whether the count is greater than zero, matching the existing opening path. The identical strict probe passed afterward. The combined renderer request timer, inbound request and WGPU timer suites passed 41 tests with 173 assertions.

The first Linux replay caught a live fixture mismatch: the stable-sort oracle still consumed queued records, while the JSON present in the checkout carried only expected results. The actual scheduler fairness case passed on Linux. I restored the three queued records in enqueue order and preserved the expected result. The full Windows timer and request suite passed again with all 41 tests. Linux is rerunning through the same private read-only mount against the corrected fixture.

After restoring the independent fixture queue inputs, the same request timer, inbound request and WGPU timer suites passed on both native Windows and Ubuntu 24.04 WSL: 41 tests and 173 assertions on each. Linux used the registered Repo launcher and a private read-only source mount with native dependencies.
