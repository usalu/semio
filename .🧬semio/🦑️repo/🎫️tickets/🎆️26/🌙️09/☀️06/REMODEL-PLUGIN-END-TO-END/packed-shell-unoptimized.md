# Packed shell with an unoptimized guest

`packed-shell-unoptimized.ts` prepares a loopback-only read-through diagnostic over the existing `candidate-1226-menu-parity` shell. It leaves the candidate, the model, the transpile cache and the pinned source unchanged. The override serves the checked unoptimized Jco factory and three raw cores, the generated bridge and host shim, the snapshot-generated Preview2 vendor files, and the actual sealed model descriptor and component receipt. The old Remodel packed entry is removed only from the diagnostic response's in-memory manifest; the old gzip paths and stale transpile receipt return 404. No optimized receipt is invented or served.

The release materialization validator requires an optimization observation for each release core. This diagnostic does not pass or bypass that validator. Its narrower supported route is the real browser worker's raw-core fallback: the actual `createPackedCoreLoaderV1` was exercised with the diagnostic manifest and returned `null` for all three new `.wasm` URLs, which directs the worker to fetch those URLs normally. Whether the complete shell requests the absent release transpile receipt remains a browser-runtime question; if it does, the override fails rather than supplying false evidence.

The no-browser `--check` passed. It verified all 1,198 candidate files into a stable inventory (digest `96d86ac9a607a22174dcc18b83b0bc1cc54d946606b1a69264de688d847a2b45`), the component's raw hash and source verdict, the semantic descriptor pack and corresponding JSON, the transpile stage key and every entry's length and hash, the freshly generated bridge and host shim, the captured-source Jco import rewrite, and the captured-lock Preview2 vendor files. Its raw primary core is `aec829ae0c473b1f00a4c95020c61b7757e2894ffb229528e0f59bb236987b18`. The verified inventory, replacements and explicit `optimized: false` marker are in `🗑️generated/packed-shell-unoptimized/provenance.json`. A ticket-local `published/📸️remodel` symlink points to the checked stage for the journey's existing raw-file comparison; the core is not copied. The check did not start a server or Chrome.

The journey's opt-in `SEMIO_REMODEL_DIAGNOSTIC=unoptimized-transpile-stage` mode requires a loopback origin, the expected core SHA and no `--packed`; it verifies the diagnostic provenance and then compares the actual HTTP raw core against the `--published` raw file before launching the browser. The journey report records the diagnostic provenance alongside the measured core. The server rechecks its inputs at startup, streams only the inventoried sources, rejects changed source metadata and stamps diagnostic response headers. A fresh browser context is required for an uncontaminated result.

Select a previously checked `unoptimized-folder-diagnostic.ts --prepare` run, provide the independently known raw primary fingerprint, and give the shell run a distinct name. The prepare run `release-870cd-prepare` identifies the linked 27 December model, its sealed source and transpile stage. It passed validation, and shell preparation rechecked all 1,195 files in the serving proof of concept. A different expected fingerprint fails before creating the shell output. This preparation launched no browser.

When browser work is coordinated, start the server in one terminal:

```sh
SEMIO_LANGUAGE=en \
SEMIO_DIAGNOSTIC_CANDIDATE=candidate-1226-design-sources-omitted \
SEMIO_DIAGNOSTIC_PREPARED_RUN=release-870cd-prepare \
SEMIO_DIAGNOSTIC_SHELL_RUN=release-870cd-0656 \
SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256=dd6af17f18499362818a99d4479024607ec2cfe3747fd9ffab1a8cc5567c7f56 \
SEMIO_DIAGNOSTIC_PORT=58366 \
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/packed-shell-unoptimized.ts' --serve
```

Then a separate governed journey can verify the exact raw core and run a chosen step, for example:

```sh
SEMIO_LANGUAGE=en \
PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" \
SEMIO_REMODEL_DIAGNOSTIC=unoptimized-transpile-stage \
SEMIO_REMODEL_EXPECTED_CORE_SHA256=dd6af17f18499362818a99d4479024607ec2cfe3747fd9ffab1a8cc5567c7f56 \
repo capacity run --memory=4096 -- repo tools exec bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️remodel-live-journey/📜️journey.mjs' \
  --url http://127.0.0.1:58366/ --keep-server --steps boot \
  --published '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/packed-shell-unoptimized-release-870cd-0656/published' \
  --out '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/packed-shell-unoptimized-release-870cd-0656/boot'
```

The initial provenance check ran without Chrome. Subsequent exact-shell results are recorded in [the release validation log](📓️release-validation-2026-12-26.md). This diagnostic does not establish a canonical release artifact, an optimized core, or a published site.

For a different packed shell built inside this ticket, set `SEMIO_DIAGNOSTIC_CANDIDATE` and use a distinct shell run and loopback port. The journey must compare against that run’s `published` directory. The diagnostic checks each served replacement against the selected sealed guest before sending bytes.
