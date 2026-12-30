# Pages visual verdict verification

`bim-pages-visual-verdict.mjs` exports `verifyPagesVisualVerdictV1({ evidenceDir, candidateSha256, browserProofBytes, verdictBytes, signal })`. It validates the full browser proof using the runner's coverage policy, binds its exact bytes and candidate pin, validates the exact pending visual manifest bytes and requires a one-to-one explicit pass for each screenshot identity and hash. Screenshots are constrained to the evidence directory, cannot use symlink paths, and are checked for a PNG signature, stable file identity and SHA-256. Cancellation is checked between operations and during file reads. The verdict is a local operator record; reviewer identity is not externally authenticated. The caller must protect and revalidate the evidence against replacement at the publication boundary.

The verdict is a closed object with schema `semio.bim.pages-visual-verdict/v1`, fields `candidateSha256`, `browserProofSha256`, `visualManifestSha256`, nonempty `reviewer`, and `checks`. Each check has exactly `group`, `check`, `screenshot`, `sha256`, and `result: "pass"`. Screenshot paths must exactly match the pending inventory.

`bim-pages-visual-verdict-vectors.json` supplies language-neutral completeness cases. `bim-pages-visual-verdict.test.mjs` compares them independently against SQLite and tests candidate, proof, coverage, review, manifest and screenshot changes, symlink rejection and cancellation. The final test run `20261230T024720178Z-69454-tow9d5` passed two tests. No browser run or actual review occurred.

Files created: `bim-pages-visual-verdict.mjs`, `bim-pages-visual-verdict-vectors.json`, `bim-pages-visual-verdict.test.mjs`, and this report.
