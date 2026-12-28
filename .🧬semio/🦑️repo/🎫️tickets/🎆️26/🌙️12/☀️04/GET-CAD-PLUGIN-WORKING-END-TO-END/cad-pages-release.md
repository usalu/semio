# CAD Pages release 9069a1f237f0

The package contains 1,522 files and 112,103,328 bytes. Independent verification in `20261227T075745169Z-35099-03fkx0` reconstructed the 340,933,536-byte CAD browser core from three content-addressed parts and matched the compiler output.

| Artifact | SHA-256 |
| --- | --- |
| Browser core | `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388` |
| Pages entry | `c5737aec342f1a1949dce6f8a2f3c9ea9ddbf37129a5dba288a2e4bacc4d14bb` |
| Static-site manifest | `5e9778fdef5948e5fd2ef7cbf6aca36c1d3dcf2292eaadfa1bf0ce6b7bbd72e2` |

## Browser qualification

- The fresh built-in drawing imported 400 objects in 7 seconds, duplicated 415 to 830 in 7.4 seconds, then duplicated 830 to 1,660 in 26.6 seconds. Reopening displayed all 1,660 exact object IDs after about 19.6 seconds. The 2,503,195-byte saved archive retained hash `2169fcfeb3acf966a4ed72151bb515dd07aa241f0565e0d2b7f9f83ec6b2f068` across reload. Exact candidate run `20261227T075750574Z-35226-kiptl4`.
- Two original Chrome tabs stayed open and the CAD drawing remained visible while the actual RC13 service worker waited. The waiting notice appeared and was dismissible without activating the worker or reloading either document. Exact run `20261227T075750573Z-35227-etf6xr`.

- With reduced motion enabled, Tab reached the named File menu and Shape viewport. Enter opened the menu and Escape restored focus. Select All, Escape, and the Box shortcut worked from the viewport. All five keyboard accessibility checks passed in `20261227T080412073Z-50804-j6fams`.

- All 13 release browser gates passed in `20261227T075750574Z-35226-kiptl4` and `20261227T075755977Z-35435-84h4b0`. Trusted pointer tests covered materials, layer inheritance, editable construction planes and hit targets with both Search and Artifact open. The camera and offline tests emitted zero runtime or network faults. Live import cancellation left the drawing at its original 15 objects and allowed the next import. Desktop and touch phone controls worked at 1400×900 and 390×844. The base drawing stabilized in about five seconds over the local qualification server.
- The preview changed during a trusted pointer drag and cleared on Escape. Committing, undoing, redoing and reopening preserved exact object identities. Keyboard numeric Line and Sphere tools and all four workspaces passed. The strict STEP round trip preserved supported geometry and bounds across reimport, undo, redo and reload. OBJ import verified 99 objects with geometry. DXF, DWG, IFC, glTF, GLB, STL and PLY each took the same drawing from 15 to 30 objects with unchanged bounds, undo to 15 and redo and reload at 30. Chromium decoded and inspected the 512×512 PNG and 1600×1200 SVG with 34 shapes.

## Publication verification

- The final publisher checks the SHA-256 and length of each compressed part, validates and scans its decoded payload, checks source paths and gzip metadata, and rechecks part integrity before staging. It excludes only verified gzip deflate bytes from plaintext matching. The final release suite passed 82 tests and 641 assertions across nine files in `20261227T080229392Z-46752-yldknt`. The independent Python zlib oracle passed in `20261227T075904370Z-38556-yekspy`. The unverified part and filename metadata cases still fail publication. Publisher SHA-256 `d787e8537a0b6ee71d1d4cc09e578b8913abe3ad8d9d55de7416b457a14c9c45`.
- The read-only Pages preview in `20261227T075851894Z-38150-ygoy9y` matched the verified candidate and retained assets path by path in `20261227T075906995Z-38673-n26xip`. The plan covers 3,031 receipt files and 221,735,549 bytes. It writes 1,511 paths, replaces the entry and 404 pages, removes the obsolete root font license notice and keeps 1,518 existing paths byte-identical. The versioned font license notice remains available.

## Installed checkout

The repository publisher installed the previewed release in `20261227T075951475Z-40368-o6d9b7` at [the CAD Pages checkout](/Users/ueli/Documents/cad.semio-tech.com). Independent verification in `20261227T080002340Z-40977-pznhmr` matched all 3,031 receipt entries and verified all 1,513 retained file digests. Both earlier release trees and stable CAD assets had zero Git changes. The installed receipt SHA-256 is `973d1baccdc5f3cb0d47891f292cd3832c4544333d85e9c09d8ab2894416a6b2`.

The same run served the installed files to Chromium, committed a Line, opened a clean drawing, reopened the saved drawing, committed a second Line and verified 17 exact objects after reload. The smoke test observed no runtime or network faults. The repository host service was restored in `20261227T080606927Z-55683-brjxln`.

Read-only Git status in `20261227T080704774Z-58405-z4i5mx` found 1,512 new paths including the receipt, two modified entry pages and one obsolete root notice removed. The local and remote refs both stayed at `1bf9d6098d73f70ffa652de5f9053140bffe1572`. The local checkout is ready for the user to commit and push.

## Qualification boundaries

- The browser application requires WebAssembly JSPI. Unsupported browsers are shown a localized compatibility message before module download.
- DWG and DXF round trips cover supported faces. Their importer reports skipped lines, arcs and text. IFC round trips preserve the verified geometry and bounds. IFC properties and spatial hierarchy are outside the current round-trip coverage. glTF, GLB and the mesh formats export tessellated geometry.
- The Rust fixes were linked into the exact browser component and qualified through browser workflows. Direct focused host-native Rust tests were syntax-checked, with the corresponding neutral fixtures independently checked. The host-native test binaries were left unrun.
- The requested Claude model variants were unavailable. Execution and read-only review used available native agents and the local tool fallback when fleet admission was unavailable.

Ticket-local scripts, inputs and Markdown reports found in the transient output folder were preserved in [release-repro](release-repro). The temporary release logs, captures and export files were cleared after all browser and install checks finished.
