# Official Export Stage Route

Read-only audit, December 4. The retained cf53 resumed serve log reports target `serve-stdio-pdf-1-7-react-prototype:prototype`, instance `.cache/b/p/m/browser/prototype/instances/c628e2a105b7ab1c/stdio-pdf-1-7`, owner `a2fyjrxog`, and origin `http://127.0.0.1:63896`. That origin is historical. The official cf53 e2e preflight passed the journey and oracle, then was cancelled during content; it is not a complete acceptance pass. Its log warned of stale source identities even though staged product identity was independently checked.

From the repository root, after checking the global product and activation prerequisites, the governed no-dependency serve route is:

```sh
S_DATA_DIR="$PWD/.cache/b/p/m/pdf-official-export-unique" SEMIO_BUILD_MODE=prototype repo --tool=semio run @semio-tech/framework-os-dev:serve-stdio-pdf-1-7-react-prototype --exclude-dependencies --skip-cache --lang=en --output=stream
```

Choose a fresh short empty data directory and unique agent owner. This is the official serve target without the dev activation watcher. Live `repo run --help` confirms exclusion executes only the named task while retaining the invocation envelope. The serve source may activate if the receipt is absent or lacks the PDF plugin: verify the existing activation receipt first to avoid duplicate activation. A reused live owner lease bypasses seeding; obtain a fresh owner or verify its actual existing instance. Capture the printed instance and serving origin and inspect that instance lease. Stale source warnings are distinct from staged-byte equality.

With `T` set to the absolute ticket directory, and `INSTANCE` and `ORIGIN` taken from the new launch:

```sh
PDF_OFFICIAL_URL="$ORIGIN" PDF_OFFICIAL_INSTANCE="$INSTANCE" PDF_ACCEPTANCE_STAGED_PROOF="$T/🗑️generated/transpile-export-command-gBLwbW/verified-components.json" PDF_ACCEPTANCE_JOBS=1 repo tools exec --light bun -- "$T/acceptance.ts" e2e
```

The URL must be an explicit loopback HTTP origin with port. Do not set component-build inputs or `PDF_ISOLATED_EDITOR`. Acceptance compares the global staged product and actual instance against the proof before and after the matrix, uses the external server without owning it, and requires English and German browser-received editor-core receipts. The proof primary editor core SHA-256 is `2a4dc9a7ec35687d94d807c71f5d44c1fd746ec7c0ee9456768b3d504d7d1522`; verify the entire receipt roster. The e2e-only report is incomplete for full acceptance because it omits gates and the connected join.

This route can in principle prove the browser product independently before the connected release link: it consumes the existing staged product, performs no Cargo build when the proof matches, and the named serve target excludes dependency tasks. It is conditional on valid prepared inputs and activation, a freshly seeded matching instance, and genuine managed capacity. It does not prove connected MCP/Hub behavior or source-cut freshness, and browser capacity may contend with the memory-bound link. No host, compiler, browser, or activation was started in this audit.
