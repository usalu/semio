# BIM raw native dispatch fixture

`bim-raw-dispatch.test.ts` creates a real release-mode BIM Vite artifact through native destination issuance inside the repository's isolated private workspace. It checks release-mode admission for `dev browser-pack bim <source> <output> --raw`, issues an invocation whose original arguments exactly match that command, and calls the actual `DevScript.run` dispatcher. The dispatcher enters the native browser-pack raw branch and consumes the fixture through `withViteArtifactV1`. The test verifies raw file content and sibling receipt path, size and digest against the independent language-neutral vector from the reader fixture.

The release-mode test passed: one test, four assertions, 11.41 seconds. Private repository retirement handled the store; no real Pages or product destination, compiler, or production artifact lock was used.

This is a dev-dispatch route preflight, not a subprocess through the top-level `📜️script.ts` entrypoint or a built BIM product. Complete process-launch and packaging acceptance remain dependent on the private authored entrypoint and a genuine governed BIM candidate.
