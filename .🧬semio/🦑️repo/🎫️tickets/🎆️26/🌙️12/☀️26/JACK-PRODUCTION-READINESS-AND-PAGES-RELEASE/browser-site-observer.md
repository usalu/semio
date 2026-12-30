# Browser-site launching observer

`browser-site-observer.mjs` is a ticket-local process observer for one future real browser-site Original. It has not been used to build a site. Its run is explicit and requires a ticket-local JSON request containing exactly:

```json
{
  "version": 1,
  "siteName": "a-short-new-name",
  "memoryMiB": 4096,
  "sourceSnapshotDigest": "<full digest observed during the descriptor capture>",
  "reason": "Replace with the actual measured admission decision and its source."
}
```

The numeric value is an example, not a measured sufficient reservation. Resolve and document the intended reservation using the then-current host admission and relevant work coordination before running. The name must be a new direct child of this ticket's `🗑️generated`, start with a lowercase letter, contain lowercase letters, digits or hyphens, and be at most 16 characters. The observer exclusively creates the empty site directory and log, and refuses pre-existing outputs. It requires execution from the workspace root and refuses disabled host capacity.

```sh
repo tools exec --light node -- <ticket>/browser-site-observer.mjs --run <absolute-ticket-request.json>
```

The lightweight outer command only hosts the observer. The actual producer is exactly `repo dev browser-site trinity-jack release --component-source=<full-digest> --site-output=<absolute-new-site>`, spawned as the single child of `repo capacity run --memory=<request> --cpu=1 --language=en -- ...`; the run-record inheritance variables are cleared for this supervised child. It streams progress and writes the full combined output to `<siteName>-observer.log`, stopping if capture fails or exceeds its bound. After the child closes, it writes `<siteName>-terminal.json` with exact inner and outer argv, cwd, request hash and reason, observed terminal code/signal, timestamps, parsed run references, publication lines and log hash. Failure may leave the empty or partial site, log and terminal record; never treat those as success or reuse them as a fresh destination.

Only after writing terminal evidence does it require the first Repo run start to name the outer supervisor, a unique matching outer finish and paired distinct nested run references, a successful matching `repo run-record show` result, matching recorded command prefix and timing, exactly one post-install site publication line, and an independently hashed complete file inventory. It also runs the existing `stage-pages.ts <site> --verify`, then repeats the full inventory and verifies the manifest and log stayed unchanged. Only then does it write `<siteName>-observer.json`. The success receipt binds the request, terminal record, log and manifest hashes, exact argv and cwd, reported run record, site ID and observation time. The observer and its local files are process-observation evidence, not cryptographic proof against someone rewriting the observer and all its outputs. The supervisor's run record still truncates argv; the receipt retains the full argv observed at launch.

[The neutral fixture](browser-site-observer-cases.json) and [light test](browser-site-observer.test.ts) exercise 25 accepted/refused cases against SQLite, including distorted argv, paired nested and duplicate/missing run references, mismatched terminal result and times, altered publication identity, and absent inventory proof. A filesystem fixture verifies that changed content and an extra file are refused. They passed as 2 tests and 53 assertions in Repo run `20261228T035729796Z-8050-ko1jy1`. No real producer or success receipt was created. Actual CLI output, exact run-record behavior, site build and cancellation handling remain unverified until a real attempt is admitted.

The fresh-editor preflight consumes the observer and terminal records adjacent to the generated site. It derives the attestation from those records and the exact component receipt, rechecks the run, output and inventory before and after the browser gates, and emits the attestation with its acceptance report. The preflight takes the raw component, transpile receipt, component source ledger, and the independently observed checkout snapshot root and full digest. [Editor proof and command](editor-browser-site-route.md)

The terminal schema `semio.jack.browser-site-observer-terminal/v1` has `cwd`, `innerArgv`, `outerArgv`, `request`, `requestSha256`, `memoryMiB`, `reason`, `site`, `launchedAt`, `observedAt`, `exitCode`, `signal`, `interrupted`, `streamError`, `starts`, `ends`, `publications`, `log`, and `logSha256`. The success schema `semio.jack.browser-site-observer/v1` has `runId`, `siteId`, `cwd`, `innerArgv`, `outerArgv`, `site`, `memoryMiB`, `reason`, `request`, `requestSha256`, `terminal`, `terminalSha256`, `log`, `logSha256`, `manifestSha256`, `repoRecord`, `verification`, and `observedAt`. Each `ends` row has `id` and `code`; each publication has `site`, `files`, `bytes`, and `out`. Re-query `repo run-record show <runId> --json` during consumption rather than trusting only the copied `repoRecord`.

The observer passes the requested full checkout digest to the producer as the native Original argument `--component-source=<full-digest>`. Both observer records carry `sourceSnapshotDigest`. The preflight compares it with the independently verified descriptor checkout and refuses a different or short digest. The new neutral cases initially failed in `20261228T041154559Z-45489-tqfgcj`. The observer and component custody fixtures then passed all 65 assertions in `20261228T041330180Z-49710-fh51lm`.

The terminal and success records bind the native output argument. The focused overlay-aware observer and publisher tests passed in `20261229T122905893Z-40431-uznc47`. The candidate is in the [native publication acceptance chain](native-publication-acceptance.md).

The current native publisher uses the English catalog line `Static site <site>: <files> files, <bytes> bytes in <out>`. The observer parses this exact form and refuses the older `Published site` form. The separate native end-title is `Local site <variant>: <destination>` and is not publication evidence. The reporter, observer and retry tests passed 36 tests in Repo run `20261229T181754098Z-74098-j29sa0`; the real-reporter and observer tests failed before the correction in `20261229T181716492Z-72758-136l59`. No native site build ran.

The active runtime seal `421345dbf2f90e64` and utility seal `5053d919b113e4e1` both contain one localization catalog at SHA-256 `898b0f2a31e02384b44adea7f5f69b40fa1ac123dec2cf3191f24f0a0664b1fb`, matching live bytes and the current English form. Neither closure includes the dynamically loaded site script or publication module. The live script emits the distinct end-title; the live publication owner invokes `sayDevV1("site.published", ...)`. The focused test executes the real reporter and independently checks the end-title owner source; it does not run a site build.
