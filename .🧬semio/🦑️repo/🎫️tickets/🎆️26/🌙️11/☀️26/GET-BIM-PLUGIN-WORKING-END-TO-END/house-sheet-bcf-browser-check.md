# House Sheet and BCF Browser Check

Set `BIM_SMOKE_HOUSE_SHEETS_BCF=1` on the existing House editor smoke after the source and served component receipt have been verified. This adds an Issues-panel BCF download and a Sheet-window PDF download; the ordinary smoke and `BIM_SMOKE_WORLD_FORMATS` are unchanged. The selectors are derived from the authored UI and renderer tree-item contract; they have not been exercised against a live browser. A missing control or download fails the smoke. This checks BCF export, not import or a round trip.

Alternatively pass `--formats all` to `bim-acceptance-runner.mjs` with its normal source, provenance and component arguments. This includes the existing World-format checks and requires the House scenario. It moves older downloads aside, captures fresh BCF and PDF into the evidence directory, and runs the independent reader with the same provisioned Python environment as the World-format checks. That environment needs `pypdf` and `lxml`. `--formats world` and the default retain their earlier scope.

After the smoke succeeds, inspect the two newly saved files with `bim-house-exports-oracle.py`, using an environment containing `pypdf` and `lxml`. It checks ZIP CRC, BCF 2.1 topic identity and the House stair issue, and reads all three nonempty PDF pages. It does not claim complete BCF or PDF standards validation.

`bim-house-exports-oracle-test.py` passed two tests against the committed BCF and PDF fixtures and corrupt inputs with the workspace Python environment. The TypeScript smoke parsed with the repository Bun tool. No browser or native build was run.
