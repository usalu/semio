# R12 large-edit phase benchmark — 2026-12-28

Prepared; **no browser or build has been run**. Obtain the browser slot from the release owner before running; the Clipboard work has priority. The tooling is ticket-local and runs the existing exact-pixel acceptance scenarios once each in sequence. It adds no product changes. The test gate's phase recorder is opt-in.

## Reproduction

Run from the shared workspace root after coordination:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-r12-phase-driver.ts' '/Users/ueli/.l/raster-bundle/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/poc-HEcjvR/site'
```

Use the run ID printed by repo and its raw output log, without editing it:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-r12-phase-report.ts' '.cache/f/runs/<RUN-ID>/output.log'
```

Confirm the reported log filename in the run directory if the repo version names it differently. The comparison rejects incomplete runs, duplicate/missing records, bad order, the wrong receipt, and input over 2 MiB. A failed gate emits partial marks for diagnosis but is not a valid comparison. The driver fixes the scenario selector, a 15-minute aggregate deadline, a 512 MiB Chromium V8 heap cap, and the normal time scale; it clears other `RASTER_*` overrides. It does not enable guest, CPU, payload or screenshot tracing. Each scenario emits at most one 4 KiB phase line; the comparison emits at most 4 KiB. Normal acceptance log lines remain present. The V8 cap is not a whole-browser memory cap.

Before and after the pair, the driver streams and hashes all 210 publication files (73,908,102 bytes) and rejects changed, missing, or extra publication files. Pinned receipt SHA-256: `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`; index SHA-256: `7105d0ef093a830d9b9f9f08e86511e8c80b2f105f6a73b7938c948a6f0b4634`. Native WASM source provenance is `1b90843317371ed76902a5536314c2768ad466828cc8c88012db6d13e0d6897b`: this is recorded provenance, not a separately recomputed raw WASM hash; the actual published bytes are checked against the pinned receipt. The driver ignores the site's `.git` directory. The read-only identity check can be run alone by inserting `--verify-only` before the site argument.

## Interval interpretation

The recorder uses the existing gate's monotonic clock and waits; the comparator reports Merge minus Flatten, as well as both values, in milliseconds. One pair is not a statistical performance comparison. The source fixture begins 4000×3000 and the gate approves resizing to 2364×1773 (4,191,372 pixels); the second layer is 700×700. Flatten and Merge use different original image formats and histories, so the pair does not isolate a single operation. Exact pixel assertions remain enabled.

- Import visibility: file supplied or resize approved to the existing visible-layer condition; fixture generation is recorded separately.
- Revision waits: visible first/second import or edit to `savedAfter` returning. This is the existing maximum IndexedDB document revision observation, not an explicit flush, a proof of disk durability, or a head bound to the exact document. The edit wait reuses the second-import baseline, so a concurrent earlier write can already satisfy it. Treat it as an observed revision signal, not isolated edit flush time.
- Action dispatch: start of menu action through completion of its existing UI helper; action visible continues until the existing image identity condition. Neither independently times native compositing.
- Export: each existing export helper's entry through its returned pixel result, including waiting and decoding.
- Reload commit: navigation start through page reload return; shell mount: reload return through shell mount; restore: shell mount through the expected edited-layer identity. Reopen export is measured afterward. The restore interval does not distinguish archive reads, hydration, replay, or rendering internally.

The 36 ordered marks also separate undo and redo visibility/export and initial export. Phase records contain only command names, mark names and elapsed numbers. This preserves the existing acceptance result and avoids recording document bytes or layer names. If a valid pair still leaves native phases ambiguous, use a separately coordinated bounded native/worker timing capture; do not infer them from these wall-clock intervals.

## Validation

- Recorder red run: `20261228T112612465Z-83592-lr62z3`; comparison parser red run: `20261228T113052706Z-96339-43fo5g`.
- Both focused suites green: `20261228T113200443Z-516-1v3x9n`, 5 tests / 15 assertions, covering phase ordering, incomplete/failure records, disabled recording, comparison, duplicate rows and wrong identity.
- Existing gate syntax and all 36 exact ordered marker anchors validated without a browser: `20261228T112736098Z-87226-squfi5`.
- Real pinned artifact read-only verification passed: `20261228T113200421Z-517-0bblfw`, 210 files / 73,908,102 bytes. Browser execution and real phase values remain unverified.
