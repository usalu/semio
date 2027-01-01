# Browser worker raw DEFLATE acceptance

The startup worker now decodes a bounded raw DEFLATE fixture through the browser's own DecompressionStream and compares every expanded byte. The startup matrix and focused capability smoke share the probe. Both require JSPI and a successful decode in the dedicated module worker before reporting eligibility. The probe terminates the worker and revokes its object URL on success, error or timeout.

The language-neutral fixture comes from the existing browser storage corpus. The acceptance test verifies its expected bytes independently with Node zlib and validates the contract with Ajv. The probe suite executes the generated worker script against Bun's native streams and checks missing capability, launch failures, timeout and cleanup. The focused run passed 40 tests and 624 assertions in `20261231T201323452Z-7849-f89g56`. Browser entrypoint syntax passed in `20261231T201343445Z-10326-n6tu4q`.

The isolated Pages stager passed receipt validation, reject and retry cases in `20261231T201323447Z-7848-6z6mqq`. Receipt v30 requires the worker decode observation. Older receipts cannot authorize this candidate.

Chromium capability smoke `20261231T201351383Z-11287-15m6tx` remains queued for capacity. The candidate Chromium, Firefox and WebKit matrix still needs to run. The browser probe establishes only codec availability and fixture correctness. Native compressed semantic History reopening remains a separate release requirement. The canonical native writer currently emits identity frames, and portable browser imports obtain a native archive copy before reserving a published version. [Native source trace](compressed-history-reopen-trace.md)

## Published startup guard

The framework release generator prefixes the actual browser support helper to the emitted startup script. The helper now returns the localized unsupported path if module-worker construction throws after reading the options, or if the exposed decompression API cannot construct the gzip stream the engine loader uses. The same gzip construction check now runs in the candidate startup matrix and focused capability smoke. The guard checks gzip decoder construction on the page, while the independent worker acceptance probe actually decodes raw DEFLATE.

The two feature-probe failures reproduced in `20261231T201710468Z-35053-4k7fac`. The neutral fixtures and actual boot cases then passed along with 144 startup and worker-policy tests in `20261231T201908691Z-49472-xmfuod`. The emitted boot path reached the unsupported alert before any manifest fetch or entry import in both refusal cases. An independent Node zlib generated the gzip frame decoded by the native stream in the test. Playwright browser execution remains queued.

The Pages checkout still contains the byte-identical installed entry, worker and release receipt. The candidate path is empty in `20261231T201839934Z-45930-99u35d`. Native describe session `88649` last reported waiting 15,027 seconds with negative 2,006 MB headroom. The artifact inventory found no owned Energy or Stdio release binaries or bundle eligible for reuse. [Artifact inventory](release-artifact-inventory-20261231.md)

## Managed browser capability results

The first managed Chromium run finished with a worker startup error on its initial blank document in `20261231T201351383Z-11287-15m6tx`. The smoke now navigates to a loopback HTTP document, matching the candidate matrix's use of a normal origin. The exact module worker and raw DEFLATE fixture passed with JSPI and page gzip construction in Chromium 156.0.8078.4 (`20270101T045524095Z-80742-yii6u2`), Firefox 157.0 (`20270101T045542414Z-81359-xsy1cm`) and WebKit 27.2 (`20270101T045542421Z-81360-jmonkw`). The loopback server and browser close after the smoke. The full matrix against a release candidate is pending.
