# Candidate and browser verification handoff

The current Pages checkout has `.semio-site.json` with 204 entries, each with path, length and SHA-256; it has no release identifier, build configuration or source provenance. It is the older deployed tree, not evidence that the pending release finished. The local-site build selects owner `os-dev:local-site:stdio-xlsx:react`; the Vite storage layout hashes this owner to `.cache/b/p/m/vite/release/9e9ee8a6edb7626c/out`. The builder checks actual Original profile `release`, links the entry, and publishes the Vite output through the artifact owner only after success. Confirm the successful current task and its `.semio-artifact.json`/input provenance before using that path; existence alone can mean old output.

The current owned publisher supports a separate candidate and exact receipt-pinned promotion. Once the release has actually succeeded, the form is:

```sh
repo --language=en '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' publish --build .cache/b/p/m/vite/release/9e9ee8a6edb7626c/out --contribution '✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json' --variants stdio-xlsx --destination '<ticket candidate>'
repo --language=en '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' promote --candidate '<ticket candidate>' --receipt-sha256 '<accepted .semio-site.json SHA-256>' --destination '/Users/ueli/Documents/xlsx.semio-tech.com' --dry-run
```

The corresponding `promote` without `--dry-run` verifies the pinned candidate receipt and its file bytes while preserving publisher-controlled retention; it does not commit or push. Verify the candidate and source/build receipt first, and inspect the dry-run changes. The promotion receipt binds published bytes, not by itself the compiler configuration or source cut.

The ticket browser journey `site-publisher-1224/journey.ts` hardcodes `http://127.0.0.1:6290/` and needs a local HTTP server; its companion `serve.ts <candidate> 6290 <generated-log>` provides Pages-like 404s, gzip and transfer logging. Run the journey once each with `en` and `de`, passing the server log and generated output folder through the repo tool wrapper. It tests import, edit, undo, export with openpyxl, reload, cache, New/Open and document persistence. This is Chromium evidence only and its selectors may need to be updated against the current release. The React mounted production adapter suite does not need a local server; it uses jsdom and fake ports, so it cannot replace the actual browser proof.

No staging, publication, server, browser or build was run during this audit.
