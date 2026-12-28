# Pages ownership review

Read-only inspection of `/Users/ueli/Documents/3d-to-2d.semio-tech.com` at immutable Git HEAD `746e1ff0daba9801a0dd42662472dc77611b2313`: `git status --short --untracked-files=all` was empty at inspection. No checkout files were changed.

| HEAD top-level family | Tracked files | Proposed review classification |
| --- | ---: | --- |
| `assets/` | 86 | Generated bundle candidate |
| `🔌️plugin-modules/` | 28 | Generated component candidate |
| `mesh/` | 93 | Published mesh asset candidate; confirm ownership and whether removal is intended |
| `site/` | 2 | Generated site image candidate |
| `index.html`, `404.html`, `.nojekyll` | 3 | Generated shell candidate |
| `🧾️packed.json` | 1 | Generated packing manifest candidate |
| `🌐️.html`, `favicon.ico`, `favicon.svg`, `🔖️favicon.ico`, `🛡️favicon.svg` | 5 | Existing site artifacts; ownership unproven, review individually |
| `🖼️assets/` | 1284 | Mixed asset tree, includes project/schema metadata; preserve unless independently verified as publisher-owned |
| `CNAME`, `README.md` | 2 | Preserve; canonical publisher protects these |
| `.git/`, untracked or other local files | outside HEAD inventory | Preserve; `.git` is protected, unknown collisions are refused |

These are candidates, not an approved ownership inventory. A tracked file is not proof it is generated or safe to remove. Inspect every proposed path and compare it with prior publication evidence before inclusion; never include unknown or protected files.

The canonical publisher reads the reserved `.semio-site.json` receipt, which was absent when inspected. Its exact minimum schema is `{"version":1,"files":[{"path":"relative/path","bytes":0,"sha256":"<64 lowercase hex>"}]}`; paths must be unique, relative, regular files, and cannot name `.git`, `CNAME`, or `README.md`. The optional `assetReleases` and `deployedRelease` fields describe already-published versioned releases and must not be fabricated for this older checkout.

After a fresh build has passed staging: independently review an explicit path list; bind it to the recorded HEAD and compute bytes and SHA-256 from the immutable HEAD contents, verifying each live file against those bytes. Under exclusive ownership of the checkout, place the reviewed receipt and run the canonical publisher with `--dry-run`; inspect every write and removal. The publisher rejects existing unmanaged differing collisions and checks each receipt hash before replacing or removing a managed file. It leaves unrelated paths alone. Recheck HEAD, status, receipt, and all bytes immediately before actual promotion. The check and apply are not an external lock against concurrent editors, so do not promote if another process can change the checkout. The report, actual proposed site output, and a fresh browser acceptance run remain necessary; none has been produced here.

The previous `🌐️.html` shell references the same generated `assets/entry-EG5wvkvP.js` and preload assets as its published `index.html` and `404.html`. The canonical publisher explicitly excludes `🌐️.html` from packaged assets because it substitutes generated entry pages. This supports treating the old shell as generated when retiring its matching asset set. The plain and emoji variants of both favicons have identical bytes. Reconcile any retirement with the actual staged manifest and retain unrelated files. The current Shooting declaration uses flat assets; no versioned-release metadata should be added to the old receipt.

The current Shooting component declares the `/mesh` collection. An independent Python check expanded its root catalog and the Metabolism collection, verified each source's GLB 2.0 header and length, and matched 93 of 93 source hashes to the existing Pages paths (`20261226T183149628Z-12272-0iunqg`). The catalog and the prior site have the same GLB paths underneath `mesh/`. The base example resolves to the 284,436-byte Plain Shape base and the forest example resolves to the 86,112-byte forest model. This supplies exact evidence for that path family. The fresh staged byte comparison and immutable HEAD check still apply at placement.

The read-only inventory at the same clean HEAD found 86 content-named Vite outputs under `assets/`, 28 files in the Shooting component, shard and preview2 vendor delivery, two site images, and a packing manifest with one entry (`20261226T190412786Z-17399-j7aboz`). The two site images match the Shooting declaration's source files byte for byte. The Shooting component carries compilation and transpilation receipts (`20261226T190420309Z-17711-3h2up9`).

The 1,284 files under the checkout's `🖼️assets/` directory all match the same relative paths under `🧰️framework/🔨️modules/🖼️assets/` by SHA-256. The comparison found zero differing bytes and zero unmatched paths (`20261226T190434040Z-18388-s37nvm`). This confirms the published mirror's ownership. Include those paths in first adoption only as needed for the staged publisher plan, preserving any content outside the reviewed path set.

The checked pre-installation receipt candidate now exists at `🗑️generated/prior-pages-receipt.json`. Its SHA-256 is `7c2f388c0ad7fb2c964d04a986d4d4fcd66ee22eb51850fa9c2cfd4aa50ed7fd`. It covers 1,498 previously reviewed managed paths and 142,387,553 bytes, including the old generated raw shell. The candidate excludes both favicon pairs and the protected domain, README, and Git data. Each candidate file was verified as a regular file with plain directory ancestors, then verified byte-for-byte against its original immutable Git blob identity (`20261226T212029782Z-52813-46s8w6`). The independent receipt reader also verified all 1,498 SHA-256 entries against the clean Pages checkout (`20261226T212040008Z-53243-sak05k`). The candidate is in the ticket only. Recheck the checkout HEAD, status, candidate digest and all receipt entries immediately before introducing the receipt for the canonical publisher dry run.

## Preserved checkout files

These unmanaged files are regular and match the original immutable Git blobs. Recheck all six after promotion. The two favicon pairs have identical contents within each pair. A canonical publication plan may report an unchanged favicon.

| Path | Bytes | SHA-256 |
| --- | ---: | --- |
| `CNAME` | 24 | `b4bbc5c9734978966fce6b170e39a1e81abfcb27f1dce07f2b21c29f9e16fb22` |
| `README.md` | 26 | `402e3c0288d1b7b7b6d39e306a0f01bdfbc7cfbf2c3abb3cd7c26a4a8084112c` |
| `favicon.ico` | 840 | `a54bfa1076d71cc4f34810cc64506b52deb537ad3a07589ca1a1a4c07ed96399` |
| `🔖️favicon.ico` | 840 | `a54bfa1076d71cc4f34810cc64506b52deb537ad3a07589ca1a1a4c07ed96399` |
| `favicon.svg` | 782 | `912c1dd47473c023facf1635ff1ad21edb4a5811dd5cf91f640327282c1825f9` |
| `🛡️favicon.svg` | 782 | `912c1dd47473c023facf1635ff1ad21edb4a5811dd5cf91f640327282c1825f9` |
