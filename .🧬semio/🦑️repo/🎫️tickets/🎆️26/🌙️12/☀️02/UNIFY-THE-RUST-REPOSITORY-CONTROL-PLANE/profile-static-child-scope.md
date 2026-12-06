# Profile Test Static Child Scope

The profile test's two `bun -e` programs constructed dynamic import strings. The test-only `⏱️profile/🧪️tests/👶️child.ts` now names the same profile and runtime dependencies as static imports, and the test names that fixture as a static dependency while launching it as a genuine child process for each prior JSON/off/timing/quiet environment. Existing assertions are retained. The generic edit-health conservative closure rule is unchanged.

The ticket's named scope probe reported before: `scoped:false`, 39 closure files, no unresolved/truncation/outside paths, with the test file as computed-import suspect. After: `scoped:true`, 50 closure files, no suspects, unresolved files, truncation or outside paths. This shows the actual child dependencies are visible to the existing owner, not that every public test starts instantly.

The direct light Repo test fallback passed 13 tests and 108 assertions, with two existing environment-dependent tests skipped. Normal `repo test-file` has the snapshot and is queued for its 768 MB grant; the scoped noEmit compiler is queued for 3072 MB. Neither queued result is represented as a pass until it finishes. The separate public snapshot cloned 184,546 entries in 86.54 seconds and declined remote upload before local admission; that snapshot delay is outside the named edit-health gate.

The public file run subsequently exited 3 as incomplete: after a source snapshot and remote-upload fallback, its 768 MB request was not admitted within the owner’s 900-second bound, so zero tests ran. Its snapshot source receipt reported 63 used files unchanged. The light suite above remains the executed functional evidence; the public run is not a pass. Scoped noEmit remains queued.

The separate 3072 MB scoped TypeScript noEmit compiler eventually admitted and exited 0 with no diagnostics.

A second ordinary public run again returned incomplete after its 900-second capacity limit, with zero tests run and remote cache HTTP 503; 63 used files were unchanged. It does not supersede the light functional pass or successful scoped typecheck.
