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
