# 🌱️ A first, smaller site of play from the finished components (2 January 2027, 02:50, read only)

## Answer so far: possible by design, not yet proven

- **Play can be built for a selection of panes.** `playSiteSelectionV1` keeps exactly the panes a site names; a group without panes disappears. So nothing missing is shown and no card leads nowhere.
- **Such a site is ONE folder.** Plug-ins lie in it, compressed. The folders modules, media and map need not be touched, and the fault of the worker script between two hosts does not arise.
- **The landing page takes any number of panes** (grid and count come from the list). One line stands in the way: a selected site always opens its first pane instead of the overview (`🟦️.tsx`, line 64). Needed: that only for a single pane, plus a row for the site and a test.

## What it could show

150 panes need 73 components (pane list of 22 November; the newer split of stdio can move some). The component `stdio` is needed by 91 of the 150 and brings only 9 new crates.

| With | Panes | Together |
|---|---|---|
| mathematical (finished) | 1 | 1 |
| + stdio, with -media, -binary, -bim (finished) | 25 | 26 |
| + stdio-image | 11 | 37 |
| + stdio-pdf | 10 | 47 |
| + stdio-cad | 10 | 57 |
| + stdio-mesh | 5 | 62 |
| + stdio-semio | 19 | 81 |

So six more components open 80 further panes. They stand right behind the first test piece in the pool. nest is finished, but play has no pane for it.

## What is still missing for the first 26

1. The component `stdio` (next but one in the pool of g1-m10).
2. The packed modules: our jobs so far brought home descriptors only. Each component has to go through transpile and `wasm-opt` on a Mac. Asked of `remote-exec`: how, and how the folder comes back.
3. mathematical is 305.8 MB; `wasm-opt` refuses above 268.4. Either the limit is raised or the pane is left out at first.
4. Whether live compiles for these components; the finished ones come from the frozen source of 31 December. Asked of `live-is-whole`.
5. The catalogue refuses every old descriptor, also of components the site does not show. It needs the selection too.
6. Browser engines and the bundle on a Mac; neither was built yet.
7. The check in a browser, in English and German.

## Answers received (03:20)

- **Source (`live-is-whole`):** none of the components compiles from live now. All of them build on `semio-plugin-window-transient`, where a file is missing, and the hub's workspace does not load. Landings start about 05:30 at the earliest. So the small site is built from the frozen source of 31 December; live only after its hub has loaded once. stdio-bim is the least sure on live.
- **Consequence:** the app itself (bundle, browser engines, catalogue) has to come from the same frozen source, or app and plug-ins may not fit together. Not checked yet: whether those parts build from that source.
- **Packing (`remote-exec`):** no way on a worker today. No way back for a finished folder, uploads of large files break off after about 50 s, and the tool for a carried job does not exist. Left: packing on the hub, one at a time. Asked of the coordinating session.
- **Files on the hub:** stdio-media and stdio-binary. stdio-bim and mathematical are built but have to be fetched again; stdio is still to be built.

## The source and the patch (04:00)

- **Packing on the hub: no** (coordinating session; the user wants no heavy work of play there). It becomes a job on a worker.
- **The frozen source is the Rust side only.** App, tools and package lists are missing in it. The stored state `fd50c6a7a00` (31 December, 14:37) has 91,536 of its 91,902 files word for word (99.6 %); the state of 22:33 has 91,090. So the site's source = `fd50c6a7a00` with the frozen folder laid over it. Framework, `✏️s`, hub and semio-tech: about 2 GB, 211,000 files. Not laid yet.
- **Two changes, not three:** the catalogue generator already leaves out descriptors of an older channel (`📽️projection/🟦️.ts:393`, "exclude"); only the later check refuses them (`:523`).
  1. The overview for a site with several panes, the single pane as before (`🎡️play/🟦️.tsx:64`).
  2. A row `play-first` in the list of sites: host `play.semio-tech.com`, 26 panes, English and German.
- **Where:** `~/.local/share/semio/play-first-site-stage/files` (3 files, one of them a new test case). For the copy only, not for live.
- **Checked by hand:** the list of sites is valid, the selection gives 26 panes (knowledge 1, documents 9, audio and video 4, bim 7, binary 5), the runtime catalogue is valid, all four selections of the test data agree. Not run: the official tests, types, a bundle, a browser.
- **To watch:** the pane list comes from the catalogue of 22 November. With the new descriptors some panes may move to stdio-text or stdio-documents; both are finished. A pane without its plug-in stops the build by name.

## The cache forgets this source

`play-again-cad-aec-energy` begins about 930 crates instead of two new ones. By the code the unit cache drops parts whose source no longer equals live after 10 to 15 minutes, except for four retained cuts of at most 48 hours. 16 of the 17 parts missing because of their source had been built from it on 1 January. Reported to `remote-exec`; the digest has to be kept.

## Correction on the cache (`remote-exec`, 04:05)

- The **shared store** does not drop parts because live has moved on; there the rule only reports. It dropped young parts for lack of room until about 18:25 on 1 January (6.4 GB then, up to 40 GB now). Most likely that is where ours went.
- The **Macs' own** stores do drop them within minutes, and the four protected cuts never covered a carried source.
- Expected, not shown: the next piece finds on the hub what this one built. To be counted at the next piece.
- Counters of the ended job: 1,185 parts compiled, 182 taken from the fleet, 1,210 stored. So it really compiled most of them; the 203 reported misses are fewer than that.

## Corrected selection: 30 panes (05:12)

The table at the top came from the catalogue of 22 November and is wrong in places. Read from the manifests of the frozen source, all 150 panes assigned:

| With | Panes | Together |
|---|---|---|
| stdio | 1 | 1 |
| + text 6, documents 7, media 2, video 2, binary 5, bim 7 (all built on 1 January) | 29 | **30** |
| + stdio-image | 11 | 41 |
| + stdio-pdf | 10 | 51 |
| + stdio-cad | 10 | 61 |
| + stdio-mesh | 5 | 66 |
| + stdio-semio | 19 | 85 |

- **mathematical is left out at first:** one pane, 305.8 MB, 4,676 MB of memory in its last step.
- `stdio-csv` and `stdio-tsv` belong to stdio-office, which waits for the XLSX repair.
- The row `play-first` and one name in `🔣️taxonomy.json` (`🗜️omitted-glb`, as on live) are changed in the copy and in `play-first-site-stage`.
- **Open:** the receipts. Two of their digests can only come from the compile; asked of `remote-exec` whether the packing row can return them.
