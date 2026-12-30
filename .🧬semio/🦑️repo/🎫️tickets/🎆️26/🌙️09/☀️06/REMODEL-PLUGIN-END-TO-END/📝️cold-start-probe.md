# Cold-start probe

Ticket-owned `🧪️cold-start-probe.mjs` measures Chromium in a new browser context, with explicit locale (`en-US` or `de-DE`) and expected native core SHA-256. It records navigation and page Resource Timing entries, Playwright context response events, the first appearance of `[data-semio-os-ready]`, and the later time at which that visible marker, a visible mode tab, and the attached Remodel Media node have all been observed. The existing shell journey uses the ready marker; the main journey also waits for the mode tab and Media node. These milestones do not prove that every interaction has completed.

The context response listener records observed responses and request timing; page Resource Timing reflects page entries. Neither is asserted to cover dedicated-worker requests, so missing packed-part entries cannot prove no transfer and the measurements cannot establish total bytes. Service workers are blocked for isolation. A new browser context does not clear host, OS, or server caches. The script checks the expected hash in the served packed manifest before navigation; after closing Chromium it fetches and verifies each packed part and streams decompression to verify the decoded core SHA-256 and length, then confirms the manifest is unchanged. This verification happens after timing and cannot exclude a transient replacement. A successful report is created exclusively, so an existing report is not overwritten.

Run only after capacity permits, with separate new output paths inside the ticket `🗑️generated` directory. The old POC core and a freshly built release core have different proof status; use the independently verified expected digest for the candidate being measured. Example invocation from the repository root (replace placeholders and reserve browser capacity through the normal owner):

```sh
repo capacity run --memory=1536 --cpu=2 -- repo tools exec --light node -- <ticket>/🧪️cold-start-probe.mjs http://127.0.0.1:57730/ en-US <expected-core-sha256> <ticket>/🗑️generated/cold-en.json
```

Repeat in a new process and distinct output for `de-DE`. The script passed `repo tools exec --light node -- --check`; it has not been run against a browser. No timing or bottleneck conclusion is claimed.
