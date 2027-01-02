# Weather exact natural-file invocation

The ShellHost natural-file action owner now exposes `invokeNaturalFileActionV1`. Its caller supplies the original effect owner, app, file, exact declared action and arguments, and the picked-file task. It rejects a different app, unsupported action/file, stale owner, missing route or missing local commit hold. It forwards task cancellation and progress to the existing paged sender; local success publishes matching open documents before releasing the commit hold. The hosted route uses the existing actor sender and owner-checked publication.

Verification: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🧪️tests` passed 10 tests (run 20270101T075824664Z-57306-xcy82o), including five new focused invocation tests and five existing lifecycle cases. TypeScript transpilation returned zero syntax diagnostics (run 20270101T075748583Z-53648-maz4m1).

The new focused tests exercise the local route using a controlled sender, not a browser or an actual guest. Hosted actor delivery, full TypeScript type checking, an independent third-party comparison and the wired BEM weather interaction remain to be verified by the integrated owner.
