# Prepared startup timing probe

Ticket-owned `🧪️startup-timing-probe.mjs` extends the existing pinned cold-start probe: it requires a loopback root, explicit locale and expected native core SHA-256, checks the packed manifest before launch, and after timing streams each part and decoded core through the existing digest verification and rechecks the manifest. It records dock-ready, visible Examples picker and a committed different example from navigation time for a fresh browser context and same-context warm reload. It records Playwright-observed core part response timing and body sizes; `🧪️startup-aggregate.mjs` summarizes first and last observed response, bytes and missing byte sizes. `🧪️startup-aggregate-test.mjs` has independent explicit fixture values including an unknown size and an unrelated response.

Fresh context is not a cold OS or server cache; warm follows the first selection and can restore state. The first-commit measurement includes user selection driven by automation and is a committed sequence witness, not a pure native computation duration. Response body sizes are not assured wire bytes. Playwright context response events may omit worker requests; zero observed requests does not prove no fetch, and cache hits can avoid network. Verification after timing cannot exclude transient replacement. No thresholds are imposed and the browser has not been run.

The initial 256 MB test requests could not be admitted. At 08:43 UTC both small checks passed via the repository's light tool route. Use a governed browser reservation and new report paths for runtime measurements:

```sh
repo tools exec --light node -- --check <ticket>/🧪️startup-timing-probe.mjs
repo tools exec --light node -- <ticket>/🧪️startup-aggregate-test.mjs
repo capacity run --memory=1536 --cpu=2 -- repo tools exec --light node -- <ticket>/🧪️startup-timing-probe.mjs http://127.0.0.1:PORT/ en-US <expected-core-sha256> <ticket>/🗑️generated/startup-en.json
```

Repeat with a distinct output and `de-DE`; compare only the same pinned candidate and report observed coverage rather than assuming worker response completeness.
