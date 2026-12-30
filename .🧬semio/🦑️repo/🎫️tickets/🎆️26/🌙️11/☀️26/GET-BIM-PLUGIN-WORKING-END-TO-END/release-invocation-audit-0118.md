# Actual release invocation and prerequisites — 01:18 UTC

The commands below are templates: substitute absolute paths and exact recorded lowercase SHA-256 values before execution. They are a reviewable sequence, not a record that this candidate has been built or accepted. Run from the repository root through `repo`. Keep the source snapshot held throughout build, packaging and acceptance, use the actual successful run's compiler receipt and component bytes, and ensure the bundle is that run's release output.

After the managed build returns its successful task receipt and exact issued source root and digest, take a continuous hold in a live repo session before packaging:

```sh
repo tools exec --light bun -- '<ticket>/bim-hold-acceptance-cut.mjs' '<issued-source-root>' '<full-source-cut-sha256>' 180
```

Wait for the `held` record with the exact source root and digest. Run the independent snapshot selection conformance under that holder before reading release assets. Keep the owner session live through packing, sealing and browser validation. If the issued generation is unavailable before the hold, retry the managed build to obtain a new checked generation. If the hold expires or its identity changes, revalidate the re-acquired cut and artifact receipts before continuing. Use the actual task-store Vite output and compiler/transpile witnesses from that build. The separate acceptance holder does not cover the preceding packaging interval.

1. Package into a fresh immediate child of this ticket's `🗑️generated` directory. The old release manifests and their independent full SHA-256 pins are required when retaining prior cohorts; omit `--previous` only if no prior cohort is part of the reviewed release contract.

```sh
repo tools exec --light bun -- '<ticket>/site/finish-1228.mjs' '<held-source-root>' '<release-bundle>' '<ticket>/🗑️generated/<fresh-candidate>' --previous '<prior-release.json>' '<prior-release-sha256>'
```

The finisher prints a **compact manifest** digest, not the installer receipt pin. It writes no native receipt yet. Its declared route is read from the resulting `release.json`; the active tree must be exactly `/🔌️plugin-modules.<16 lowercase hex>/🏬️bim/` as validated by `bim-site-route.mjs`.

2. Bind that candidate to the actual compiled component and generate the distinct native receipt. This modifies only the fresh candidate; it refuses an existing seal.

```sh
repo tools exec --light bun -- '<ticket>/pages-install.ts' --seal '<ticket>/🗑️generated/<fresh-candidate>' '<actual-component-sha256>'
```

Record the returned `receiptSha256` separately from the compact manifest digest. The seal checks the candidate component receipt and transpile receipt against the component SHA, immutable release trees, host file/total limits, and required host files (`pages-install.ts:109–148`).

3. Run acceptance against the sealed candidate, supplying every reviewed compiler-relevant source input and its exact digest. Include `--source-cut` so custody is held and verified; it is optional in the parser, so omission is not proof of an immutable capture. No `--scenario` selects the full pinned default set including narrow and short-outage scenarios. `--house-isolated all` runs the House IFC, GLB, gbXML, SVG, BCF and PDF as separate browser phases and still runs the paired IFC/BCF oracle. The separate House Viewer scenario remains in the default set. Use these phases to release each browser before the next artifact; the historical combined sweep was terminated during gbXML.

```sh
repo tools exec --light bun -- '<ticket>/bim-acceptance-runner.mjs' --publication release --site '<absolute-fresh-candidate>' --candidate-pin '<receiptSha256>' --source-root '<held-source-root>' --source-cut '<held-source-cut-sha256>' --provenance '<actual-cargo-provenance.json>' --component-sha256 '<actual-component-sha256>' --source-sha256 '<source-file-sha256>=<relative/compiler/input>' --house-isolated all
```

Use repeated `--source-sha256` for all required reviewed source paths. The actual compiler provenance, publication module, served receipt and WASM cores must agree; the runner records candidate receipt/route, component receipt, input digests, manifest and output evidence, checks publication before/after and receipt/manifest between scenarios. A selected `--scenario` intentionally runs only that selection even on a pinned release, so its successful exit is not a full acceptance claim. The semantic wall-preview check remains opt-in as `--scenario wall-semantic-preview` because simultaneous Plan/World visibility has not been demonstrated on the candidate. Existing performance and upgrade gates are separate from this command.

Run a second invocation with the same held source and candidate pins, removing `--house-isolated all` and adding `--scenario library-two-tab`. Its receipt must identify the exact saved document, the follower taking ownership from the first page, and exact checkpoint and model identity after reload. Browser-library ownership and the separate folder endpoint have independent evidence.

When `visual-review.json` is present, the successful command has finished its automated checks. Review every listed screenshot against its explicit instruction and exact SHA-256 before treating browser acceptance as complete. Record each visual verdict against the same candidate and component pins. A missing screenshot or a failed visual check is unresolved release evidence.

4. Only after acceptance, the installer can validate the actual reviewed Pages checkout and exact baseline, without publishing:

```sh
repo tools exec --light bun -- '<ticket>/pages-install.ts' '<absolute-fresh-candidate>' '<absolute-Pages-checkout>' '<baseline.json>' '<baseline-sha256>' '<receiptSha256>' --check
```

The `--check` path verifies checkout root, Git HEAD/index and full file inventory and rejects an interrupted publish; it does not install. `--apply` is the actual checkout write and is not authorized by this audit.

The default IFC oracle uses `repo tools exec uv -- run --offline --no-project --python 3.12 --with ifcopenshell==0.8.4.post1`; the exact Python runtime and package must already be in the offline uv cache or the oracle fails. `--ifc-reader installed` uses a managed Python and verifies both installed distribution and module versions are exactly `0.8.4.post1` before the oracle. At inspection the generic registered Python had no IfcOpenShell, while a managed environment had matching `.dist-info` and module files under `.cache/b/d/m/python/environments/workspace-4e0967347c06989d/lib/python3.14/site-packages`; presence alone does not prove import/ABI works. The managed-Python selection uses the first enumerated `*/bin/python`, so multiple environments require particular care. Browser launch uses the repository Playwright path `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`; Chromium 1248 directories were present, but no browser or executable launch was tested.

Read-only receipts: `20261230T011812300Z-52577-fdyxjh` (interfaces), `20261230T011817911Z-53273-7d7e24` (package/seal), `20261230T011825026Z-54280-935zix` and `20261230T011834125Z-55715-6v7qxn` (local files), `20261230T011829074Z-54907-l6s3o8` (browser path). No build, candidate seal, actual acceptance, Pages access/write or installation was run.
