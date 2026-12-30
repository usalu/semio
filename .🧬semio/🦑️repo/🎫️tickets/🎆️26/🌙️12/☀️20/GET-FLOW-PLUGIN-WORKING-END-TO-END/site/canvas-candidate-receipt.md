# Receipt-bound canvas frame diagnostic

The existing ticket-only canvas check accepts a published candidate directly. It validates the official publication receipt, starts the existing server with the receipt file hash map, rechecks the receipt after browser work, and writes the candidate, release, receipt SHA-256, unchanged status, browser channel and cases into a unique `🗑️generated/layout-check/candidate-*/report.json`. Server closure is guaranteed by the candidate wrapper. Existing positional-origin mode remains unbound and retains its previous report location. This diagnostic is not the promotion gate.

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/canvas-layout-check.ts --candidate=<published-folder> --browser-channel=chrome --only=frames
```

The 2,000-node synthetic workload, two zooms, 240 frame intervals, p95 ≤ 20 ms criterion and paint check are unchanged. GPU arguments follow the existing acceptance pattern: Metal ANGLE only on macOS, with WebGPU/GPU flags across platforms. The reported WebGL renderer is still from a separate canvas. A changed receipt fails the diagnostic; receipt file contents are checked on each server request. A browser startup failure can occur before a report is written. As with acceptance, browser channel identifies the requested channel rather than an externally verified browser version.

Neutral command-mode cases use an independent Ajv schema to classify candidate, origin, self-test and invalid combinations, including platform GPU flags. The existing actual pinned-server test exercises accepted, unlisted, modified and missing file cases. The new source-boundary check confirms the real diagnostic is wired to the official gate, pinned server, receipt recheck, and unchanged budget; it is not an end-to-end browser test. Test-first missing-module run `20261229T183242559Z-55416-nnvn93` failed as expected. Final focused Bun run `20261229T183406379Z-58567-6ocmj7`: 3 passed, 30 assertions. Bun transpiler parse run `20261229T183416023Z-58957-hf6x3h` passed for both changed TypeScript sources. No candidate browser, heavy build, cross-platform browser run, or production source change was performed.

SHA-256 of changed ticket files:

- `canvas-layout-check.ts`: `f026caea639af50880683b5dbdea9867b2e7e0c10b2b9d9dc08838eb8bd856f8`
- `site/canvas-candidate.ts`: `35546b529c11d700643dcf84610d4f45b7697d85b0a60ac12e3ff7f06e3cab86`
- `site/canvas-candidate.json`: `574fb4450a538dafb6ba238bd67c19c888c92c04e83ec802d5f5f3507a20b737`
- `site/canvas-candidate.test.ts`: `30e93a8b2268702c78ee08f26b7700ea273d3f799db225fd8568026e1ba3503e`
