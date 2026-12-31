# Candidate acceptance preparation

The authored verifier runs the `fresh`, `walk`, `pagination`, `editor`, `cold`, `estimate`, and `assembly` focused Chromium groups against the pinned candidate and native core, plus the broader Chromium, WebKit, and Firefox journeys. `walk` navigates all 24 reconstructed photos; `pagination` imports 26, edits and clears an unplaced camera pose prior and checks undo and page-selection retention. `editor` and `cold` require all four camera/photo visibility combinations, with `cold` comparing three original images. The canonical Chromium catalog opens `demo-session`, `synthetic-orbit`, and `demo` sequentially, checking declared counts and stream IDs; this is not proof of reopening the same example or of media identity reuse.

The pagination group previously omitted `--gallery-previews`: it did not check that either page actually loaded distinct images. The verifier now requests that check and rejects evidence without its report step. `🧫️gallery-acceptance.json` is the shared acceptance vector; the focused test checks its schema with Ajv, verifies every required step is independently necessary, and checks the invoked flags.

From the repository root, once the producer has emitted one *fresh* `os-dev:local-site-candidate:remodel:react` record, set `candidate` and `receipt_sha256` to that record's path and receipt, and `native_core` and `SEMIO_REMODEL_EXPECTED_CORE_SHA256` to the Remodel entry in its independently authenticated `nativeCores`. Set `pages` to the existing `remodel.semio-tech.com` checkout. These are inputs, not guessed artifact locations:

```sh
ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
export SEMIO_REMODEL_EXPECTED_CORE_SHA256="<independent-core-sha256>"
candidate="<fresh-candidate-absolute-path>"
receipt_sha256="<candidate-receipt-sha256>"
native_core="<independent-core-absolute-path>"
pages="<existing-remodel.semio-tech.com-checkout>"
repo capacity run --memory=3072 -- repo tools exec --light bun -- "$ticket/📜️verify-remodel-local-site.mjs" "$candidate" "$receipt_sha256" "$native_core"
```

After the verifier succeeds, set `evidence` to its single printed `VERIFICATION_OUTPUT` path and run only the installation plan:

```sh
evidence="<printed-VERIFICATION_OUTPUT-path>"
repo tools exec --light bun -- "$ticket/📜️install-remodel-local-site.ts" "$candidate" "$receipt_sha256" "$evidence" "$pages" --dry-run
```

The evidence reader rechecks report hashes, the candidate receipt and native core, and the installer also validates the destination and candidate before planning. Do not run `🐍️verify-and-install-native-remodel.py` for preparation: it calls the real installer immediately after the dry run. The verifier audits before and after browser journeys but the emitted record does not preserve the producer's original candidate/core lease throughout those journeys; see `📓️28-candidate-core-consumer-boundary-1559.md`. A passed sidecar run is not proof of held same-Original custody.

Helper checks, from repository root:

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️focused-gate.test.mjs' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️authored-flow-coverage.test.mjs' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️site-journey-verdict.test.mjs'
```

Result: 24 passed, 0 failed. The new assertions first failed on the omitted step and flag, then passed after the verifier change. A separate Python receipt-parser probe could not start because pinned CPython 3.14.4 is absent (`g1-m01-226`); the direct Bun verifier and installer commands do not invoke that Python helper. Repo MCP was not exposed in this session (`g1-m01-220`). No fresh candidate browser run, installer dry run, build, or publication was performed.
