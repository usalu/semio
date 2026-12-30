# ju stage composition

`🗑️generated/ju` is the single cumulative successor to `jq`, `js` and `jt`; it includes their changes and supersedes them. It has no `after` entry and should be tested as one candidate.

All 36 distinct live bases matched, including shared base declarations. The sole source overlap was `site/🟦️.ts`: the script verified that `js` differs from live only by the reader's import, re-export and removal, then applied exactly that delta to `jq` while preserving `buildLocalSiteProductsV1` and `site:preview-build`. The merged site's SHA-256 is `f4717e9a86cc7818b1b8607fb6e9d6b6df41efd04292720b0edbdf5ccd007861`.

The result contains 48 files and retains both `jq` deletions and the `jt` session-catalog deletion. New files were checked absent from live; stage input manifests, file lists, file hashes and live bases were checked again after the copy. Every output byte was checked against its selected input or the explicit merged site; the longest absolute path is 249 characters. The source stages were not modified.

Manifest SHA-256: `jq` `a849c5b9ee1a8bd3d72e05e29fe601201c68f41e406ef71d2fbfc5b4438d4389`; `js` `a62c106766a9b9993436f46f34d4e746676cf711f98e9b9ae0836eb50a7a884f`; `jt` `a05c95f4000a83da482057e2e862118533e2683ae64368dd96ecb893be03448f`; `ju` `2da7e4ceca2c0e1e35bb74748bb04de2e09948a19560c5d3b413cff4f306a098`. The `jt` owner confirmed its files immutable before composition. No overlay, test or landing was started for `ju`.

The subsequent exact Repo overlay matched all 48 source bytes and all three deletions. The light run `20261228T034640457Z-75436-k7jw3t` passed 58 tests with 168 assertions. Formal Repo stage test `20261228T034456779Z-69256-vt3pqe` passed all six requested files, including preview production, failed-build publication, the Vite environment, Flow routing, Trinity boot and the shared IFC regression. The declared Trinity Vite module also loaded successfully against the overlay. That import used the generated ordinary catalog present on this machine, so it does not prove a clean-cache import. The `jn` production landing was still live and waiting on TypeScript admission.
