# Portable large-font restore gate

The optional `sweep-portable-font.ts` opens a generated one-page PDF, selects its word through the real canvas and imports a font via the editor's file chooser. It observes browser storage, saves, reloads the same browser session and saves again. Both saves are examined independently by pypdf and MuPDF. It is not part of the primary Rel8 suite and has not been run in a browser.

`portable-font-oracle.py` takes the repository's ShareTechMono TrueType as input and adds a deterministic 400,000-byte private table under the generated ticket directory. FontTools independently reloads it and checks the seeded table and the q/u/i/c/k cmap; this run produced a 443,284-byte font. The seeded table is synthetic and creates incompressible size for the source-boundary test; it does not represent a naturally large glyph repertoire.

The Save oracle checks that each reader extracts “quick” and associates it with the edited embedded font. FontTools decomposes the selected source glyph outlines and compares them against outlines in the embedded font program. The readers must agree on an embedded program. A legitimate font subset need not preserve the synthetic table or whole source bytes: the selftest verifies both a full font and a 5,416-byte FontTools subset that explicitly drops the table. An unedited source PDF is rejected. This oracle uses the same FontTools outline comparison for both independently parsed reader results; it is not two independent font-outline implementations.

The journey records an aggregate IndexedDB size change and checks visible document-row values for a literal raw or base64 copy of the large source. It explicitly reports `opaque` when no literal is identified, and even a match is only a document-row observation: it does not prove which row is the current effective folder mirror. An archive that subsets before persistence may legitimately have a small delta; that does not fail the Save oracle, but it does not demonstrate a large-font archive restoration. A real pinned effective-archive/receipt witness is still needed before claiming full large-source custody. The gate's pass is the reload/font semantic result; inspect `sourceCustody` and `archive.largeDelta` separately.

Validation performed without Chromium: FontTools fixture creation and glyph check, positive full/subset two-reader oracle and unedited negative, and Bun TypeScript transpilation. No PDF editor import, archived reload, Save, or product success has been verified here.

Run separately after a static candidate is served:

```sh
PDF_PANE_URL=http://127.0.0.1:PORT/ PDF_JOURNEY_OUT=portable-font-run SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- <ticket>/sweep-portable-font.ts
```

Set `PDF_ACCEPTANCE_PYTHON` to an environment containing pymupdf, pypdf and fontTools if the repository-managed uv lane is unavailable. The path above is the current machine's state directory; use the local equivalent on another platform. The gate does not change primary suite configuration or product files.
