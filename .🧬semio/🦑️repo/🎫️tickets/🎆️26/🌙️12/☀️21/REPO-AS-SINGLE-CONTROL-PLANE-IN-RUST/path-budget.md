# Path budget with a 20-character user name and the checkout in `Documents/semio`

Limit 256, lengths in UTF-16 units. Figures describe the tree **with** `ports/windows-short-root/windows-short-root.patch` applied. Checkout roots: macOS 43, Linux 42, Windows 45. Short roots: macOS `~/.l/<4>` 35, Linux `~/.l/<4>` 34, Windows new `C:\.l\<4>` 10, Windows today (and when the drive root is refused) `~\.l\<4>` 37. Nothing was run on Windows.

## Build lanes (longest path)

| Lane | host / component / browser | Before the patch |
|---|---|---|
| macOS below the short root (compiler child key stays 8; `ports/short-crate-name/` shortens the one crate) | 253 / 255 / 246 | 257, 1 package over |
| macOS fallback inside the checkout | 256 / 254 / 249 | unchanged |
| Linux, now below `~/.l` | 245 / 243 / 238 | 262, 13 packages over |
| Windows, now below `C:\.l` | 221 / 219 / 214 | 265, 81 packages over |

The envelope law "every Cargo package fits" passes and matches the independent Python computation.

## Python and Gradle

| Tree | macOS / Linux / Windows with the patch | Before |
|---|---|---|
| Python environments (folder `python/environments` → `py`, 16 → 8 hex in the name; stays in the dependencies partition) | 253 / 252 / 244, 0 over | 277 / 276 / 280 |
| Gradle user home (Windows: `<short root>/g`; macOS and Linux keep the present place) | macOS and Linux over, Windows 250 | 301 / 300 / 303 |

Python was not moved: moving alone still gives 261 on macOS, and the environments are inside the storage custody of the dependencies partition, which also holds `node_modules`.
Gradle on macOS and Linux cannot fit under a 20-character home: the path below the Gradle home is 237 characters and its layout is Gradle's. A move would not reach the bound, so nothing moves there and nothing is downloaded again.
The old folders stay on disk until they are removed; the "generated trees" envelope test keeps failing while they exist.

## Checkout, captures and source lanes

Longest path, and files over 256 in brackets. Sources are tracked or trackable files outside ticket folders (198,612 files, longest 210).

| Sources | checkout | capture `c/<12>` | lane `s/source-<8>` | frozen lane |
|---|---|---|---|---|
| macOS | 254 | 261 (167) | 264 (401) | 271 (1268) |
| Linux | 253 | 260 (115) | 263 (317) | 270 (1087) |
| Windows new | 256 | 236 | 239 | 246 |
| Windows refused drive root | 256 | 263 (317) | 266 (576) | 273 (1770) |

**Not fixed on macOS and Linux.** Captures and lanes are already below `~/.l`; what is too long is inside it. `~/.l/<4>/` is 36 characters on macOS, so 210-character sources leave 10 characters for the lane part. That needs:

1. Capture id 12 → 7 hex (`c/<7>/` = 10). The run-record `idCharacters` and the Rust retained reader follow the same schema.
2. Stage folders `.t<pid>-<8 hex>[-n<namespace>]` (18 to 31 characters, files are written below them) → at most 7, with the owner kept in a record next to the folder.
3. Lane folders at most 5 characters (`source-<8>`, `compile-health`, `broken-sweep` become 5 hex), pool names through the same rule, `.frozen` → `.f`.

The table and list above describe the tree without the next patch. `ports/short-capture-names/` (see its `plan.md`)
shortens capture ids, stages and lane names to at most 7 characters, with ownership held in records.

## The three envelope tests that failed in the real tree

| Test | Cause | In the patch |
|---|---|---|
| selected graph refusal reports distinct selected packages | the refusal became data (`key`, `values`); the test still read lines from `message` | fixed, passes |
| every tracked or trackable file fits | ticket folders only | listed below, nothing renamed |
| the trees the bootstrap generates fit | Gradle and Python under `.cache/b/d` | see above |

Also failing before the patch, found on the way: `🩺️doctor/🧪️tests/🟦️.ts` (`graph.image-missing` has `"command": "{command}"`, which the rule schema refuses; the policy schema requires `default` without declaring it; a fixture fact `host.attachedImages` is not in the schema).

## Caches the code does not bound

Present content of this macOS checkout; the Windows figure is 45 + 1 + the relative length.

| Tree | Longest relative | Windows | Over |
|---|---|---|---|
| `.cache/b/d` bun-cache, j, generation | 201, 184, 139 | 247, 230, 185 | none |
| `.venv` (`lib/python3.14/site-packages`; Windows `Lib/site-packages` is 12 shorter) | 180 | 214 | none |
| `node_modules` | 148 | 194 | none |
| `.cache/b/t` toolchains | 195 | 241 | none |
| `.cache/scratch` | 152 | 198 | none |
| `.cache/b/l`, `c`, `p`, `o` | 144, 115, 84, 34 | 190, 161, 130, 80 | none |
| `.nx` | 25 | 71 | none here |
| `.cache/b/n` (Nx), `.cache/b/g` (graph) | not present | unmeasured | |

`bun.lock` (1786 packages) allows deeper trees than are installed: the deepest entry is 217 characters for the directory alone (`…/binding-wasm32-wasi/…/@emnapi/wasi-threads`, an optional binding that is not installed here), which would be 263 on Windows. 2 entries are over with their `package.json`. The deepest installed directory is 123. `uv.lock` (114 packages) names no files, so `.venv` comes from present content only.

## The 20 longest tracked paths outside ticket folders, with a shorter name (nothing renamed)

| # | now | then | path | rename |
|---|---|---|---|---|
| 1 | 210 | 202 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧫️fixtures/🧬️mutations/🎥️camera/🧾️wire/🦠️case/🔣️.json` | `🧾️wire/🦠️case` → `🧾️wire` |
| 2 | 210 | 199 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/🎨️set-vector-style/🟰️nop/📸️snapshot/⬅️before/🔣️.json` | `🎨️set-vector-style` → `🎨️style` |
| 3 | 210 | 204 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/👁️layer-visibility/🟰️nop/📸️snapshot/⬅️before/🔣️.json` | `👁️layer-visibility` → `👁️visibility` |
| 4 | 210 | 176 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏟️create-curtain-wall-type/➕️adds-explicit-lines-and-a-solid-panel/📸️snapshot/⬅️before/🔣️.json` | `🏟️create-curtain-wall-type` → `🏟️curtain-wall`, `➕️adds-explicit-lines-and-a-solid-panel` → `➕️lines-and-panel` |
| 5 | 210 | 195 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/👍️approval-record-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `👍️approval-record-deletes-middle` → `👍️approval-middle` |
| 6 | 210 | 195 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/📐️template-record-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `📐️template-record-deletes-middle` → `📐️template-middle` |
| 7 | 210 | 195 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/🔬️analysis-record-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `🔬️analysis-record-deletes-middle` → `🔬️analysis-middle` |
| 8 | 210 | 202 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/🧱️program-element-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `🧱️program-element-deletes-middle` → `🧱️program-element-middle` |
| 9 | 210 | 206 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model/🎚️config/🧪️tests/🧫️fixtures/🎥️set-camera/🟰️set/📸️snapshot/⬅️before/🔣️.json` | `🎥️set-camera` → `🎥️camera` |
| 10 | 210 | 186 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🕳️leakage/🆑️change-velocity-squared-term-coefficient/⛔️refuses/📸️snapshot/⬅️before/🔣️.json` | `🆑️change-velocity-squared-term-coefficient` → `🆑️velocity-squared` |
| 11 | 210 | 186 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🕳️leakage/🆑️change-velocity-squared-term-coefficient/✅️applies/📸️snapshot/⬅️before/🔣️.json` | `🆑️change-velocity-squared-term-coefficient` → `🆑️velocity-squared` |
| 12 | 209 | 198 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/🎨️set-vector-style/🟰️nop/📸️snapshot/➡️after/🔣️.json` | `🎨️set-vector-style` → `🎨️style` |
| 13 | 209 | 203 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/👁️layer-visibility/🟰️nop/📸️snapshot/➡️after/🔣️.json` | `👁️layer-visibility` → `👁️visibility` |
| 14 | 209 | 200 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/🖼️set-render-mode/🟰️nop/📸️snapshot/⬅️before/🔣️.json` | `🖼️set-render-mode` → `🖼️render` |
| 15 | 209 | 200 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/⏱️playback-clock/✅️set/📸️snapshot/⬅️before/🔣️.json` | `⏱️playback-clock` → `⏱️clock` |
| 16 | 209 | 175 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏟️create-curtain-wall-type/➕️adds-explicit-lines-and-a-solid-panel/📸️snapshot/➡️after/🔣️.json` | `🏟️create-curtain-wall-type` → `🏟️curtain-wall`, `➕️adds-explicit-lines-and-a-solid-panel` → `➕️lines-and-panel` |
| 17 | 209 | 194 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/⭐️priority-record-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `⭐️priority-record-deletes-middle` → `⭐️priority-middle` |
| 18 | 209 | 201 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/🏗️infrastructure-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `🏗️infrastructure-deletes-middle` → `🏗️infrastructure-middle` |
| 19 | 209 | 201 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/🏢️organizational-deletes-middle/📸️snapshot/⬅️before/🔣️.json` | `🏢️organizational-deletes-middle` → `🏢️organizational-middle` |
| 20 | 209 | 194 | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🗑️delete/👍️approval-record-deletes-middle/📸️snapshot/➡️after/🔣️.json` | `👍️approval-record-deletes-middle` → `👍️approval-middle` |

A shorter name must be applied to every sibling that uses the same segment. These 20 renames do not by themselves lower the maximum much: further files sit just below them.

## The 83 git-tracked ticket files over the limit on Windows (path below the ticket, length from the repository root)

Tickets are below `.🧬semio/🦑️repo/🎫️tickets/`. "gone" marks a file already deleted in the working tree.

### `🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END` (1)

- 213 `dwg-retained-prepared/✏️s__🔌️plugins__🗄️stdio__🗿️artifacts__🖊️dwg__🏅️standards__🔟ac1024__🪆️subsets__✳️any__🚪️io__📤️export__🦀️.rs.diff` (gone)

### `🎆️26/🌙️10/☀️18/GET-CODEBASE-RUNNING-END-TO-END-AGAIN` (11)

- 216 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`
- 216 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts.absent`
- 216 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts.absent`
- 215 `conc-cargo-tools/backup/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/♻️replay/🟦️.ts.absent`
- 215 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts.absent`
- 215 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧾️fetched/🟦️.ts`
- 214 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts.absent`
- 214 `conc-cargo-tools/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts.absent`
- 214 `xplat4-g-tools/staged/freespace/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- 214 `xplat4-g-tools/staged/freespace/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts`
- 214 `xplat4-g-tools/staged/freespace/backup/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚀️launch/🟦️.ts`

### `🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION` (12)

- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/2911062f69a5c61e0789a956142fd6eac616088cf1a87a7e245d4271601ace6c`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/314cd23b64c8ea95278386aaee97ce4dd769957d909829990a17c19112f1a8ea`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/45889f006d5f12519e30c0e31d1242e905f3c56a482bfe723971875984939c20`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/48988b675fe54268fc27fbc917e34576ea9cf069688d8b205eea1a3b3270eb61`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/515ab7c045da2bf2cb6ea63e068523719e19fdff3f688d09e86ab3447c051aa9`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/6a9bb9f6cc2fd0d1dc61d4ba15cbe6b602011ea0fc0597660ff00e71bf074cfe`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/af1ca3eb831380d3be1fc189401c5132bc106b88a93486d32a9f9a19736eca85`
- 213 `🧰️scripts/serve-claim/proof/p-912f1e7cd7/blobs/f6204edf6540a0f4c8a1f752600b8eaeabbfe758924ca01c73c653eed9fcc591`
- 212 `🧰️scripts/precheck/🧪️chain-fixture/root/base/1f5ba7663bfe708c3082bd349b8c47c44d15d0b78ca7b7f945efed452c9aa88b`
- 212 `🧰️scripts/precheck/🧪️chain-fixture/succ/base/34b99528acc913c53cc8bb87e1f40b85290001a1a384bd0aebe7b878f8086269`
- 211 `🧰️scripts/precheck/🧪️refined-fixture/P/base/1f5ba7663bfe708c3082bd349b8c47c44d15d0b78ca7b7f945efed452c9aa88b`
- 211 `🧰️scripts/precheck/🧪️refined-fixture/Q/base/1f5ba7663bfe708c3082bd349b8c47c44d15d0b78ca7b7f945efed452c9aa88b`

### `🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END` (14)

- 216 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧫️fixtures/🌊️drain.json.patch`
- 215 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🧪️tests/🧬️daemon.ts.patch`
- 215 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪤️deletion-guard/🧪️tests/🐍️.py.patch`
- 215 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪤️deletion-guard/🧪️tests/🟦️.ts.patch`
- 213 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs.patch`
- 213 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🧾️objectsum/🦀️.rs.patch`
- 212 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/📖️texts/🔣️.json.patch`
- 212 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🧬️schema/🔣️.json.patch`
- 212 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json.patch`
- 211 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/♻️retirement/🦀️.rs.patch`
- 211 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs.patch`
- 211 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs.patch`
- 211 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/♻️retirement-lift.ts.patch`
- 211 `afr16-local-patches/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.d.mts.patch`

### `🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS` (41)

- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/♾️physical-invariance/🥒️.feature`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌡️blackbody-exchange/🥒️.feature`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🚀️export-performance/🥒️.feature`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🦴️forward-kinematics/🥒️.feature`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🦶️centre-of-pressure/🥒️.feature`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🚀️export-performance/🔣️.json`
- 216 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`
- 215 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts`
- 215 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌊️flow-exports/🧱️expect/🟦️.ts`
- 215 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🚰️hydronic-coupling/🥒️.feature`
- 215 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-glyph-edges/🥒️.feature`
- 215 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/✂️section/🟦️.ts`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌉️simply-supported/🥒️.feature`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️axonometric-depiction/🟦️.ts`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧍️front-projection/🥒️.feature`
- 214 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🪞️representation-copied/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/tsconfig.json`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🎭️style/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🔭️views/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌊️flow-field/🧱️vitest/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌊️flow-model/🧱️vitest/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏃️inertial-consistency/🐍️.py`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏃️inertial-consistency/🟦️.ts`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/💧️vapour-pressure/🥒️.feature`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/📑️multiview-sheet/🥒️.feature`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🙈️visible-feature/🥒️.feature`
- 213 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧍️two-foot-stance/🥒️.feature`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/〰️path-flattening/🥒️.feature`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌊️flow-view/🧱️vitest/🟦️.ts`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏗️rigid-trees-3d/🥒️.feature`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/📐️dimension-clearance/🟦️.ts`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🔄️continuous-rotation/🐍️.py`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️lateral-spread/🥒️.feature`
- 212 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🫀️two-node-gagge/🥒️.feature`
- 211 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🟦️.ts`
- 211 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`
- 211 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎞️clip-sampling/🥒️.feature`
- 211 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🔭️multiview-coverage/🐍️.py`
- 211 `🧰️sonnet-suites/landing/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🦴️forward-kinematics/🟦️.ts`

### `🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END` (4)

- 213 `land-stage-r/merged/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗓️scheduler/🟦️.ts`
- 212 `land-stage-audit/merged/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts`
- 212 `land-stage-r/merged/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts`
- 211 `land-stage-r/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗓️scheduler/🟦️.ts`

## Change needed in the replica mesh collector (owner a3eb, sync code, not edited)

`🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` looks for short roots only in `~/.l`: the walk at line 1203
(`<short>/x/<directory>`) and the `build-views` area at line 1220. Both must take every place the schema names,
`definitions.Protocol.const.shortBase.collected.parents` of the checkout snapshot: `{home}/.l`, `{checkoutParent}/.l`,
`{drive}.l` (Windows) and `{chosen}/o` (`SEMIO_LAND_CACHE`). Without it, lanes and compiler images of a checkout on a
second volume or a Windows drive root are never collected by the mesh. In a claimed place (`{drive}.l`) a folder is this
user's only if `claimedShortRootV1(folder,user)` of `📸️checkout-snapshot/🏠️short-base/🧭️route/🟨️.mjs` says so.

## What moves, and what it costs

| Place | Moves on | Content that needs the network |
|---|---|---|
| Darwin compiler image (`~/.l/<4>/x/p-<8>`, CARGO_HOME inside) | nowhere | not affected |
| Python environments (`python/environments` → `py`, oracles → `po`) | every OS | none: rebuilt from `python/uv-cache`, which stays |
| Gradle user home | Windows | downloaded artifacts |
| Cargo image `.cache/b/r` (lanes, CARGO_HOME, toolchains) | Linux, Windows | registry and toolchains: a move of the whole image downloads them again |

The last two rows are open for existing Linux and Windows installations: only the compile outputs (`r/m/u`) should move.

## Still open

1. Captures and source lanes on macOS and Linux (up to 271), see above.
2. Ticket folders: a path law for them, or shorter slugs and no source copies.
3. Gradle on macOS and Linux (2 entries).
4. Declared machine state: `maximumDirectoryCharacters` 120 is far above what Cargo below it allows (about 277 already at 64 characters, computed before the budget change).

## Linux and Windows lane move: taken out (2026-12-22)

`ports/windows-short-root` no longer moves `.cache/b/r` on Linux or Windows, and no longer changes the envelope budget (account length, checkout templates, `cacheDirectory`). Only the Gradle home on Windows still moves. This replaces the rows above that describe the lane move.

Moving only the compile outputs (`.cache/b/r/m/u`) and leaving `CARGO_HOME` and the toolchains in the checkout is not a routing rule: every consumer derives both from the partition root, the outputs as `<partition>/m/u`. A search of the patched tree finds 58 such lines in about 35 files (16 of them Rust), and the ledger carries `u/o`, `u/e` and `u/a` inside the partition image. A link from `u` to a short root does not help, because the limit applies to the spelled path.

What it needs: one accessor for the compile store in TypeScript and one in Rust, used by every site; a `moved` row for `.cache/b/r/m/u`; a ledger partition of its own for the moved outputs; then the realistic Linux and Windows templates back in the budget. Until then the budget does not measure a realistic checkout on those two platforms.
