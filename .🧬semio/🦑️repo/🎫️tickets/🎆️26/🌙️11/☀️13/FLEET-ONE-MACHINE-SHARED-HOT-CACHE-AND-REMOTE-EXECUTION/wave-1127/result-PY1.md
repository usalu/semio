ready to land: /Users/ueli/semio-wave-sp/1204/PY1/stage-a (PY1a, 14 files) and stage-b (PY1b, 7 files, independent); precheck prints OK for both

# PY1 (12/05): the dangling `~/.local/bin/python3.14` link

## Cause
- The two links (`python3.12`, `python3.14`, both dated Oct 22) are leftovers of the old `uv python install <series>` provisioner: uv named its directory after the series (`cpython-3.14-macos-aarch64-none`) and put the link in `~/.local/bin` itself.
- Provisioning later moved to the checksum-pinned fetch (`provisionInterpretersV1`), whose directory name comes from the pin file (`python.cpython.series.<s>.distributions[].directory`, e.g. `cpython-3.14.4-macos-aarch64-none`). Nothing creates, checks or repairs a user link any more, so the old ones dangle forever.
- Verification looked only at the interpreter (`bin/python3` found by a prefix scan), so `repo tools verify` said `ok` while the link was dead. The registry (`managed-python` locator) and the test toolchain already use the pinned directory, so only link users (PATH `python3.14`) broke.

## Fix (PY1a)
- One source of truth: the pin file's `distribution.directory`. New `pythonInterpreterLinkV1(series, host, toolsRoot, home)` derives link path and target from `pythonInterpreterBinaryV1`; layout key `python.layout.userLinks = ".local/bin"` (schema-first, `RelativePath`). Windows hosts publish none.
- New member `tool-setup/🔗️links`: pure state decision (`ok|absent|dangling|mismatch|foreign`), `readToolLinkV1`, and `publishToolLinkV1` (private link beside it, then one `rename` over the place: atomic; a non-link place is never replaced).
- `verifyToolV1` for python rows: a version-ok interpreter with an absent, dangling or mismatching link is `differs` with a typed en/de message (`linkAbsent|linkDangling|linkMismatch|linkForeign`, plus `linkPublished` for the setup log). The receipt shortcut in `setupToolsV1` no longer vouches for a row whose link is wrong. `repo tools setup` (python provisioner) publishes the link after the interpreter; a foreign place fails the setup with the typed `linkForeign` text.
- `ToolContextV1.links` is a port (`NO_TOOL_LINKS_V1` in tests); public re-export `pythonInterpreterLinkV1` in the toolchains package entry.

## SEMIO_TEST_PYTHON_BINARY defaults (PY1b)
Four tests used `process.env.SEMIO_TEST_PYTHON_BINARY ?? "python3"` (bench open, fleet, planning; selection scope). They now call `managedTestPythonV1()` (new, in `testing/toolchain/pinned`, re-exported from the testing package): the runner's binding when set, otherwise the registry's managed interpreter, refused bilingually when not provisioned; never PATH. (Left alone: native/libc tests that hard-code `/usr/bin/python3`, out of this theme; `incremental` test already demands the binding.)

## Proof (one overlay, nice 15, deleted; direct bun, `--timeout 120000`, pinned 3.14.4)
- links test (new, 6 tests, independent Python oracle for plans and file inspection): green. It builds a private tools partition + home in a temp dir: red = link to `cpython-3.14-...` dangling, `verifyToolV1` says `differs` ("is dangling" / "läuft ins Leere"); green = `setupToolsV1` with the publishing provisioner makes it `ok`, `readlink` equals the installed path, only `python3.14` in the directory (no private link), second publish is a no-op (same inode), mismatch is replaced, a regular file is refused and untouched.
- Real machine, read only (stage code, live tools partition and real home): `python` and `python-oracle` are `differs` in en and de, naming both links as dangling and the installed targets (before: `ok`).
- Existing tests: tool-setup main + step-progress + receipts 46 pass; pinned + testing/toolchain + toolchains 46 pass (new test for `managedTestPythonV1` included); the 4 oracle tests with the binding unset: 28 pass, 4 fail, identical 4 failures on live (fleet/open runner tests: stale installed `repo` binary says `unknown command <runner>`), not related.
- Stage-restricted `tsc`: only pre-existing errors (`🕸️graph/🧭️discovery` line 84, step-progress test lines 126/150/151, untouched by this stage).
- Live not edited; `~/.local/bin` not touched. Overlay and its tsconfig deleted; no APFS mounts.

## Other managed links in `~/.local/bin` (read only)
18 links: 16 resolve (`agent`, `cursor-agent` to cursor-agent versions; `cargo`, `rustc`, `rustup` to `~/.cargo/bin`; `cmake`, `ccmake`, `cpack`, `ctest`, `ninja` to uv tools; `node`, `npm`, `npx`, `corepack` to Homebrew; `dotnet`, `go`, `gofmt`). Only `python3.12` and `python3.14` dangle (same cause). The others are installed by their own tools, not by this provisioner.

## After landing
Run `repo tools setup toolchains python python-oracle` once on this machine: it replaces both links atomically (nothing to do by hand). Until then use the 3.14.4 path from the 03:55 addendum.
