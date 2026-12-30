# Referenced Conflict Versions

Read-only check of the bounded local conflict ledger. Each kept path was hashed if it remained under the local lost directory; otherwise the matching content-addressed fleet blob was read and hashed. Missing or inaccessible files are unverified, not proof of deletion. The ledger contains at most 1,000 records and is not a complete worktree audit.

Checked 600 records: {'store': 553, 'unverified': 14, 'kept': 33}.

| Path | SHA-256 | Result |
| --- | --- | --- |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` | `b8bf7469d6c1c2d60adcbf15c8a09cdc2e57fb80ac13c6c7cbef206336e9d984` | neither checked location matched |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` | `e039ebb03497b6108bee8b187abba828e0ecd150d0aa66c35ef879076551dc28` | neither checked location matched |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | `e9710e8473fdc5965b5a20657688596ca6d091ff1e06ef824069602d448765e5` | neither checked location matched |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` | `1c121d67faf7fe9b13f70cf609b2bfdc294df83ce21dac35336a4518b757ed72` | neither checked location matched |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` | `bc8613019c315726de6b790bc0fab8c420cf8e4f0825846ec73062d568a3dc99` | neither checked location matched |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | `07edf50fab6055ecb6c8aa454dfb044a68a5ff078ccaefbb5e552c6d94115e00` | neither checked location matched |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` | `1ae66bf437f6531e6008ef4f284dd2ce1725a5e0f10911541dcf6b1ad364c10c` | neither checked location matched |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` | `9d799dad527fcbb7addca3a2a1383d509c54f3a4d4457c0eaace149fc85c676e` | neither checked location matched |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | `cca2a32b8279204b6a736fc49db4a7f3b2b3e95e94a49f0882c0c2895f604d0a` | neither checked location matched |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` | `8c5f37f86196c921fd34a3a67d71a19b4a5ea7a121224ae8dbfaf7044c68ec90` | neither checked location matched |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` | `8bab059c74ad0fdb1fa38bc51e1c044447fb54c359e9e774cca135dd5d0299cd` | neither checked location matched |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/📏️volume/🔣️.json` | `37b697c625ddf3d5824718d6030560415f996be286eb9e11568ec96787e8adb1` | neither checked location matched |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts` | `ef598ccf767e143083f323556b07f5c34c0da6f5a825a778883f04c356461cf2` | neither checked location matched |
| `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts` | `a4e9923cc5a19d72f2a586b0f77eae9b7591e35c0d4305a6a6b4d809377a75a3` | neither checked location matched |

## Live Worktree Check

All 14 listed historical digests differ from the current corresponding live files. The conflict ledger marks at least the sampled first three as originating on the server and not retrievable; this does not establish whether other copies exist.
