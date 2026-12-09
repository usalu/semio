# Micro-Commit Routing Fix

## Cause

The old installed Go launcher sent `micro-commit` to the build-script router. The native CLI owns this command, so the build router rejected it as unknown. Fixing the standalone Rust seed alone did not replace the executable already on PATH.

## Changes

- Route `micro-commit` to the native/domain path, including when preceded by `--language`.
- Show the existing bilingual native-CLI installation guidance when the standalone seed receives this command.
- Add seed-route vectors and a shared entrypoint vector for `micro-commit`.
- Add a public-process regression for routing to the native micro-commit workflow.
- Build and install the native frontend through `repo run repo-mcp:install`.

## Verification

- `repo test-file` for `launcher/📥️install/🧪️tests/🟦️.ts`: passed (7 tests), including compiling the seed and checking its native route and installation guidance.
- The launcher route-contract test attempt was blocked by existing contract checks in that suite (missing feature metadata and Go adapter); it did not reach the route assertions.
- The first `repo run repo-mcp:install` attempt failed because the sealed build snapshot lacked a Cargo workspace manifest. A subsequent install completed successfully.
- A fresh `repo --version` reports launcher 1.1.0; `repo micro-commit diff` exited successfully and printed the staged diff without modifying the index.
- The focused public-process micro-commit route test passed through `repo tools exec --light bun`.
- `repo test-file` for the public-process suite was blocked before executing tests by an unrelated captured-source import refusal for `@tailwindcss/vite`.

## Follow-up: Piped Bullets

The native commit verbs used stdout's terminal status to decide whether to read stdin. When stdout was a terminal, a piped bullet list was discarded and `prepare` printed the request for bullets even though they were supplied.

The commit verbs now check stdin's terminal status instead. Input and bullet-file read failures are reported rather than treated as empty input. A public-process regression builds an isolated repository from the existing commit fixture, pipes its bullets to `prepare` with terminal stdout, and checks the resulting message and unchanged index. It reproduced the reported error against the previously installed frontend.

The first isolated Rust test attempt waited more than 20 minutes in the capacity queue and was stopped without disturbing other work. A subsequent local run passed four focused micro-commit tests, including prepare, index preservation, and input-read errors.

The updated frontend installation was stopped after more than an hour: concurrent changes to build inputs caused nine source-observation retries, with another build still running. A sealed-snapshot install had previously failed because its snapshot lacked the Cargo workspace manifest, and the fleet test attempt found no eligible worker. The installed frontend has not been verified with this fix. Keep this ticket open until installation succeeds and the public-process regression passes against the installed executable.

On retry, the public-process regression still reproduced the reported error. An install requested with `--source=snapshot` fell back to the live tree because `snapshot-base-lock-busy`, then waited more than eight minutes for another agent's `repo-mcp:build` product lane. The attempt was stopped without disturbing that build. Retry installation when the lane is available, then rerun the public-process piped-bullets regression before closing this ticket.
