# Repeat restore acceptance

`sweep-repeat-restore.ts` is a dedicated browser journey. The exact release watcher schedules the 1.2 MB case after the session, Forms and extended groups. It requires the exact served URL and its static core proof. The release assembly binds the capture to the staged PDF component and then compares each staged core to the exact compressed or plain file in the frozen site. Chromium's first network delivery is checked against those file digests before the repeat sequence starts. It rejects test environment overrides for timeouts, noise filters, tracing, devices and memory behavior. A distinct output directory under this ticket’s generated directory is mandatory.

The default fixture is a fresh JVM-free `reload-1200k.pdf`; `3m` and `8m` are explicit optional cases. The fixture generator uses seeded random RGB pixels, a red page marker and one normal text label; it does not use a JVM. The repeat journey generates its own isolated fixture set before launching Chromium. The journey opens the original, identifies the newly opened archive relative to the pre-open keys and waits for that exact key to have a stable SHA-256, applies Edit one, waits for a changed stable archive and reloads. It checks Edit one, applies Edit two, Saves, waits for a second changed stable archive and reloads again. It checks both edits and Saves again.

`repeat-restore-oracle.py` opens the original and both Saves with MuPDF and pypdf. It compares MuPDF drawn-image sample hashes, dimensions and positions; independently, it compares pypdf-decoded image stream sample SHA-256, dimensions and bits per component. It checks both readers retain original text and both edit markers. The report includes the source file hash, both Save file hashes, and each reader’s aggregate image evidence hashes. The pypdf sample comparison intentionally does not prove equivalent color-space semantics; MuPDF’s image digest and bounding box check is an additional independent witness. An image-resource equality failure can flag harmless unused-resource changes; inspect the mismatch rather than relaxing it silently.

Every operation and the whole journey have finite timeouts; the product’s own watchdog and budgets are unchanged. The new opt-in session console cap is 1 MB with 64 retained faults; any discarded line or fault fails the test. The session’s existing callers keep unlimited logging. Memory warning samples are phase-stamped and limited to 16; dropped samples fail. A reported Wasm linear-memory threshold sample is the first observed crossing, not a measured live-heap or peak value. IndexedDB archive SHA sampling can itself briefly allocate browser-side memory; it is not a guest Wasm allocation measure. The shared Save helper reads each downloaded file into a JavaScript byte array, so process memory during the harness includes that test overhead. These limitations matter especially for the optional 8 MB input.

Validation before the real browser run:

- Bun parsed the runner and shared kit; `console-budget.test.ts` passed two tests covering UTF-8 byte caps, drop accounting and the unchanged unlimited default.
- `repeat-oracle-selftest.py` passed its deterministic small PDF positive case and rejected both a changed image sample and a missing marker. MuPDF and pypdf each independently detected the altered sample.
- The oracle also accepted the real 1.2 MB source compared with itself in both readers. These checks do not prove that the application’s Saved files pass.
- No out4 repeat journey has yet run. The release watcher uses the shared static server runner, an isolated loopback origin, and the proof bearing the same capture name.

Once the audited out4 site and rel7 core proof exist, serve the site on a dedicated loopback port and invoke from the repository root with these PDF settings and the prepared acceptance Python:

```sh
PDF_PANE_URL=http://127.0.0.1:6304/ \
PDF_STATIC_CORE_PROOF=<ticket>/🗑️generated/rel7-coreproof.json \
PDF_JOURNEY_OUT=out4-repeat-1200k \
repo tools exec --light bun -- <ticket>/sweep-repeat-restore.ts 1200k
```

The `3m` and `8m` cases require separate admitted runs and distinct output directories. A passing gate requires the separate static core delivery verdict, two reader checks, both reloads, both saves, no console drops/faults or archive refusals, and no memory-marker overflow. The primary large gate also continues to run its individual 1.2 MB, 3 MB and 8 MB cases.

The static proof generator passed plain and gzip success cases, rejected an altered core and an altered Cargo receipt, and bound all three actual rel5/out3 cores. No response was rewritten. The out4 browser delivery and repeated restore still await the fresh site.

The key selection reads the browser folder's opaque key and effective visible archive. It skips deleted records and uncommitted mirrors, and reads the staged archive only when the published aggregate matches. For the seeded incompressible test fixture, the initial archive must be at least 75% of the input PDF size so the small companion record cannot pin the test early. After selection the journey reads the same archive key throughout, with no size floor on later updates. Offline Bun and SQLite checks cover opaque keys and mirror states. Actual IndexedDB behavior remains a browser gate.

The runner's `repeat` selection requires an explicit `--core-proof` path. Other selections reject that option. The proof is structurally checked before server startup and checked against actual HTTP response bytes in Chromium. Three added neutral plan cases and the mock watcher passed after failing with the old gate list.

A loopback HTTP check using the actual static server delivered all three previously sealed rel5 compressed core files with matching SHA-256 and exact byte lengths. The latest candidate still requires Chromium delivery verification and the two reloads.
