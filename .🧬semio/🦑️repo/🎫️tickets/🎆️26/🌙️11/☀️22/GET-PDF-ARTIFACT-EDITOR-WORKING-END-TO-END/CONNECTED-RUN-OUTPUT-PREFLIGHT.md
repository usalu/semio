# Connected run output preflight

The connected owner prints `Connected PDF report: <path>` only after its browser child exits successfully. The report is `🗑️generated/hub-local-<random>/evidence/connected-pdf-peers.json`; `live-chrome-export.pdf` and `live-agent-export.pdf` are siblings. Hub authentication and logs are in the parent `hub-local-<random>` directory. The private Vite/agent runtime directory is removed during cleanup.

The browser report must have `pass: true`, two verified delivered editor-core observations, stable staged PDF and successful close and peer cleanup; the report must also satisfy `connectedPdfVerdicts` for the same product, catalog, two authenticated peers, pointer and caret, history, agent insert/undo/redo/native save and chrome save. Acceptance additionally compares both PDF bytes with their reported SHA-256 values and independently checks each saved PDF with PyMuPDF and pypdf. After the report is produced, the equivalent individual content checks are:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
D="$(dirname "$REPORT")"
repo tools exec --light uv -- run --no-project --with 'pymupdf==1.26.7' --with 'pypdf[crypto]' --with fonttools python -I "$T/oracle-content.py" live-export "$D/live-chrome-export.pdf" 'Shared PDF caret probe' 'Shared PDF agent insert'
repo tools exec --light uv -- run --no-project --with 'pymupdf==1.26.7' --with 'pypdf[crypto]' --with fonttools python -I "$T/oracle-content.py" live-export "$D/live-agent-export.pdf" 'Shared PDF caret probe' 'Shared PDF agent insert'
```

These oracle commands alone do not verify the report's hashes or the connected verdicts; acceptance performs those bindings. Use the actual report path printed by the run as `PDF_ACCEPTANCE_CONNECTED_REPORT` for the final gate.

The connected child starts with the owner's live `workspace` as cwd; it does not run its TypeScript browser harness from the retained Cargo source snapshot. Live root Vite and Playwright 1.64.1 packages, Hub catalog and GIS package links, and repository-managed Chromium and headless-shell revision 1248 directories exist. The b0164726da11 snapshot also has Vite, Playwright and those Hub package links; its own browser-cache path is absent, which does not block the described live-cwd route. File presence does not establish transitive import resolution or an executable browser launch. No process, build, browser or memory reservation was started for this check.
