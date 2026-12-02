ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H366/stage (gate check passed via `repo land check --lane=H366b`: all gates passed, nothing applied; log 🗑️generated/H366/check2.txt). Land alone, no ordering needs (touches only the sandbox protocol, its schema and one new test).

# H366 short sandbox root for native-build tests (live red)

Cause: `layout.maximumRootLength` was 90 and the sandbox parent stays under the OS TMPDIR whenever `<TMPDIR>/st` fits 90-16. macOS TMPDIR (/private/var/folders/xx/<28 chars>/T) gives a 75-char root; the native process-contract route adds 186 characters below it (incremental object path 261 > 256), so 10 native-build tests fail on live. The budget was not derived from the deepest path below the root.

Fix (one place, all tests): `testSandboxParentV1` already falls back to the short host base (/tmp, C:\tmp, one dir per user) when the candidate exceeds the root budget. The budget is now declared from the deepest known build path:
- sandbox/🔣️.json: maximumRootLength 90 -> 56; new layout.deepestBelowRoot (artifacts/process-contract/i-000000/i/m/o/c-000000/compiler/prototype).
- sandbox/🧬️schema/🔣️.json: deepestBelowRoot required, documented.
- new sandbox/🧪️tests/📏️path-law/🟦️.ts (2 tests, 7 expects): longest allowed root + deepest directory, three worst units (build_script_build, nat_*), real path-envelope policy (all incremental, codegen temp, lto temp), posix and win32 flavors, must pass at 56 and refuse at 60; plus a real sandbox of this host under the real TMPDIR: root length within budget, deepest paths <= 256.
Measured: deepest suffix 199 chars (thin-lto temp) -> max root 57; 56 chosen. macOS root becomes /private/tmp/st501/<6>/<8> (34 chars) instead of 75; Linux /tmp/st<uid>; Windows <drive>:\tmp\st.

Proof (ran on the coordinator, no fleet worker had headroom): `repo land check --lane=H366b`: limits, typecheck (74.9 s), suite-law (285 s), tests (306 s, 24 files incl. the new path-law file 2 pass) all passed. Earlier run (check.txt) with the test inside the concurrency-law file failed only because that file runs git ls-files in a non-git overlay; moved to its own file.
Not run: the 10 native-build tests themselves on a long-TMPDIR host after landing (they will pick /private/tmp/st501 by the same function); no Windows host.
Open: tests with their own mkdtemp(tmpdir()) are unaffected and outside this fix.
