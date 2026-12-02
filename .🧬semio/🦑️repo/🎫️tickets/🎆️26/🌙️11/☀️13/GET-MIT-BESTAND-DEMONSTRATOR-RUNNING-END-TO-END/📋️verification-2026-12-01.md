# Demonstrator Verification 2026-12-01

The existing ticket remains open. The browser acceptance target `repo run @semio-tech/mit-bestand-demonstrator:test-e2e --lang=en` captured snapshot `8de7f6d60ae3` but was cancelled after the project graph slice waited over 30 seconds for capacity: minimum 2622 MB requested and 238–1373 MB available to the request. No browser tests ran.

The prototype activation directory `♻️mit-bestand/🧺️demonstrator/dist/♻️activation/prototype` is absent, so the isolated E2E service cannot be started directly without building its activation prerequisites. The target depends on prototype activation and browser provisioning before serving.

A file-first attempt for the locale and examples tests returned `No such file` for the locale test, although both paths exist in the live tree; it exited 2 with a concurrent-change freshness warning. A direct native suite was cancelled after 79 seconds waiting for a 512 MB grant, behind other queued work; it did not run. No product failure has been established by these attempts.

## Source suite follow-up

Prototype lane receipts are resolved in `.cache/b/p/m/browser/prototype/runtime/react/<lane>/activation/🔣️receipt.json`. Only `s` and `stdio-xlsx` React receipts are present; generator, energy, and fem3d are absent. The union receipt is produced from lanes on read, so its absence alone does not establish that lanes are missing.

Direct `repo ./📜️script.ts test` failed before execution with `Original parent Script process invocation required`. The configured single-worker Vitest suite was run through `repo capacity run --memory=768 -- repo tools exec vitest -- run --config ./🧪️tests/🎚️config/🟦️.ts`: 95 passed, 10 failed. Eight branding assertions pointed to the old demonstrator manifest; the apps and correct bilingual labels now reside in the procedural, CAD, puzzle, and GIS component manifests. Two expected lists predated the current catalog and dependency closure. The tests now use the current owners and lists, and the test target declares those manifests as cache and closure inputs. The rerun passed: 5 test files, 105 tests, in 37.97 seconds. Browser acceptance remains unverified.
