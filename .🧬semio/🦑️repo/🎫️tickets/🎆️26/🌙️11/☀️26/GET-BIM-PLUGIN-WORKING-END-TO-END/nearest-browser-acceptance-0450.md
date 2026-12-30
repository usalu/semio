# Nearest browser acceptance and candidate path, 04:50 UTC

The immediately available browser target is the existing local Pages checkout `/Users/ueli/Documents/bim.semio-tech.com`, not the new candidate. Its `index.html` exists and its `release.json` currently hashes to `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`, the descriptor in the historical baseline. The baseline file `🗑️generated/pages-resume-baseline-1229.json` hashes to `f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a`; the full 2,701-file baseline was checked at 01:48, not rechecked here. This is a true app site, so a localhost-hosted browser check can exercise its existing product, but cannot prove the newer source or candidate. Historical 6347 browser results contain known failures; do not relabel them as current acceptance.

From the repository root, an example focused true-browser baseline run, with an available port and a fresh ticket output directory, uses two managed commands in separate terminals:

```sh
repo tools exec --light bun -- '<ticket>/site/pages-server.mjs' '/Users/ueli/Documents/bim.semio-tech.com' 6347 '<ticket>/🗑️generated/baseline-requests.log'
repo tools exec --light bun -- '<ticket>/site/first-visit.mjs' 'http://127.0.0.1:6347/' '<ticket>/🗑️generated/baseline-first-visit' 2
```

Replace `<ticket>` with this ticket's absolute path and verify port availability, baseline integrity and browser runtime before launch. The server command remains running until cancelled; output is ticket-local. The first-visit script is a focused real browser scenario, not the complete release gate. Additional historical examples and limitations appear in `acceptance-1228.md`; the older shell wrappers use direct tools and do not by themselves establish current full release evidence. No server or browser was started here.

No actual newly assembled candidate exists: `🗑️generated/ame` is absent, while the 12-path `preview` and seven-path `export` follow-up directories exist. The last confirmed lock report was 2/254; a fresh status must be read from its owner rather than inferred from that timestamp. Do not start a duplicate resolver. Current assembly source requires **both** preview and raw-export native receipts, in addition to the held source receipt, completed lock report and review pin. Its interface is:

```sh
repo tools exec --light bun -- '<ticket>/bim-candidate-assembly.ts' --verify '<ticket>/🗑️generated/ame-source.json' '<source-receipt-sha256>' '<completed-lock-report-sha256>' '<lock-review-sha256>' '<preview-native-receipt>' '<export-native-receipt>'
repo tools exec --light bun -- '<ticket>/bim-candidate-assembly.ts' --capture '<ticket>/🗑️generated/ame-source.json' '<source-receipt-sha256>' '<completed-lock-report-sha256>' '<lock-review-sha256>' '<preview-native-receipt>' '<export-native-receipt>'
repo tools exec --light bun -- '<ticket>/bim-candidate-build.ts' '<ticket>/🗑️generated/bim-candidate-source.json' '<candidate-source-receipt-sha256>'
```

Use the actual reviewed native receipts and freshly verified pins; a stage directory or stage.json hash is not automatically its native receipt. The source receipt previously recorded as `f0a12f482f69f6aa4188ba8281b478581c5b6199e5b84883105b17b3da28055e` must be rechecked. The current preview receipt previously recorded as `5caf447622c3d7a9af5950e80bb6f2a64107b26ed11483c9ef440061f98f2d01` also needs revalidation. The completed lock report, its review pin, and exporter receipt were not established by this inspection. The guarded private builder has fixture evidence but has not produced this actual release.

The newer `repo dev browser-pack bim <source> <output> --raw` now provides reader-held raw export with a file digest receipt, as described in `browser-raw-export-review.md`. It requires an issued Original and exact issued source, with both paths inside its workspace and fresh output. The earlier handoff audit identifies the private build's external machine-state product layout as incompatible with that lexical source guard; the new raw command does not by itself prove the old layout now passes. A supported workspace-internal product layout or an explicitly owned handoff must be demonstrated on the real candidate, retaining reader/source provenance. Raw-export fixture tests do not establish an actual artifact.

After an actual governed release, verify compiler/component provenance, export and bind exact raw bytes while held, finish and seal the candidate, then run `bim-acceptance-runner.mjs --pages-full` with the exact candidate receipt, held source cut, component SHA and compiler provenance. The complete invocation and separate visual, speed and upgrade evidence are in `release-invocation-audit-0118.md` and `pages-browser-proof-0244.md`; the former's older packaging example must be updated for the current finisher's required baseline/checkout arguments when previous cohorts are supplied. A local baseline run or unsealed raw Vite output cannot produce a current-candidate acceptance proof.
