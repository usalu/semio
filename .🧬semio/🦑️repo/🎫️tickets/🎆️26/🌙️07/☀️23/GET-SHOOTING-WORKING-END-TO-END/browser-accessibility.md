# Pages accessibility acceptance

The installed receipt `59aa7f7be7e5d336b5c1509e097d3b08180ca6b65e2af4e3069d27f7a7729802` was checked with Chromium and axe-core using WCAG 2.0, 2.1, and 2.2 level A and AA rules as supported by axe-core. The audit ran with the drawing visible on desktop and a 390 by 844 touch viewport, and repeated each scan with File commands open. The browser decoded a real drawing before each scan. The runner is `run-browser-acceptance.py --case accessibility`.

The published build had serious `label-content-name-mismatch` and `target-size` violations (20261229T185834676Z-82271-qtl85d). The English and German language buttons measured about 21 pixels wide on desktop. Zoom In measured 13.3 by 24 pixels and Fit 19.9 by 24 pixels. The empty document-name control measured 6.4 by 29 pixels. Axe also flagged the language choices and actual-size zoom label on mobile. No rule failed on mobile with the menu open. Axe records rules that still need manual review, including contrast over layered surfaces and the scrollable mobile menu.

The source now places the visible label first for language choices, actual-size zoom and document rename. Toolbar buttons and language choices meet a 24 CSS pixel minimum on desktop, with larger coarse-pointer targets. A kept, unnamed document gets the localized document title even if the focused surface cannot keep new documents. The source keeps the stored name empty and uses the existing display-name numbering. A missing document and an unlisted document without persistence still produce no title. Five language component tests passed in Bun with JSDOM (20261229T185710351Z-79095-jx6qp7). All eight neutral name vectors passed against the real helper and confirmed that presentation leaves catalog names intact (20261229T185955861Z-85210-tv31hk).

The 18:57 UTC staged frontend build preserves the canonical native component and awaits the bundler reservation (20261229T185749847Z-80643-olf8bt). Candidate browser scans, native run results, and physical promotion remain pending.


The focused browser oracle rendered the actual shared React language, rename and drawing controls with the released stylesheet. Chromium reported no label or target-size violations across all four combinations of locale and desktop or phone width (20261229T190132607Z-89694-4vmfiq). All seven controls met the 24-pixel bounds in each run, and the fixture required their spoken names to begin with the corresponding visible text where applicable. This is a component check. The full candidate still needs the site-level scan.


Two inconclusive axe checks also have direct interaction evidence on the installed build (20261229T190420471Z-96936-f698yi). From the desktop select, Space opened a listbox whose ID matched `aria-controls`, and Escape closed it. On the mobile File submenu, ArrowRight entered the submenu when needed, and Home and End moved focus to the first and last enabled commands and scrolled them into view. The test identified 25 enabled commands. The scan still reported the known name and size failures on the installed build. Contrast checks that depend on layered surface colors remain open.

The full candidate acceptance runner now requires the site-level accessibility check before the existing browser and network journeys. The frontend build acquired its 1,500 MB reservation and started from six hash-pinned source files. The focused actor Cargo run also began compilation. Neither run had a terminal result at 19:05 UTC.


## Frontend bundle recovery

The first frontend candidate stopped before emitting files because the six-file overlay did not include the current document transfer module's `library-mode` dependency (20261229T185749847Z-80643-olf8bt). The relative import resolves in the live workspace. The frozen copy was missing the actual module. Static review found that the current transfer module also uses the archive warning listener, which in turn uses the current document-query decoder and the exported byte-reference guard. The two superseded retries were canceled before bundling (20261229T190711051Z-4995-x82ca4 and 20261229T190848954Z-8753-wd47bm).

`stage-accessibility-update.py` now pins the current library-mode owner, archive reference owner, query entry point and three decoder modules, and byte-reference export beside the original six frontend sources. The closure review checked the exact relative files and directly named runtime exports in the frozen baseline. It did not establish browser compatibility. The 19:09 UTC candidate run rechecked the installed 1,515-file baseline and canonical native component and then requested its frontend reservation (20261229T190905456Z-9382-dc7qsn). The physical Pages checkout still contains the accepted baseline.


## Document routing and archive dependency checks

Seventeen archive and browser-query tests passed before the candidate bundle. They covered byte-reference serialization against SQLite, strict archive member receipts against Ajv, portable round trips, and rejection of late or foreign query responses (20261229T191037613Z-12731-hgco2m). The library tests revealed a stale assertion expecting the mode expression directly in the folder lookup. The check now verifies the same data flow when the computed mode is stored in a local variable.

The kept-document route had a distinct failure. A stale folder catalog entry could match the requested ID first, sending the browser-owned document through a folder open that then refused library mode. The production route reproduced the refusal in a mode-enabled fixture (20261229T191359296Z-20316-g106vf). It now uses the existing mode-aware folder lookup before dispatching to the owner. Thirteen Vitest cases passed after the change, including the exact overlap, folder precedence, browser fallback for an unlisted ID, and preservation of known archive members when history is unavailable (20261229T191416818Z-21216-mk2j08).

The 19:09 UTC candidate was submitted before the kept-document routing repair. A candidate carrying that repair needs the current scope module and its document export and import dependencies. The installed Pages inventory still matches the previous receipt in all 1,515 entries and reconstructs the exact Wasm from its three parts (20261229T191023787Z-12170-m7hw2l).


The current kept-document scope cannot be copied into the frozen release with only its direct imports. It calls the newer browser library's `storeShownV1` method and passes a publication callback to `keepImportedProgramV1`. The frozen library has no `storeShownV1` and its older `keepImportedProgramV1` accepts no callback. Copying that scope alone would risk New, import, and restoration behavior. The accessibility candidate therefore retains its original 13-source plan. The separately tested routing repair requires a coherent browser-library build before static promotion. The native actor run and accessibility candidate were still live at 19:15 UTC.


The Pages dependency-recovery tool now resolves relative import failures from the importing file. Previously it resolved those failures from the Vite working directory, which sent the missing library import to an unrelated folder. The recovery path rejects candidates outside the frozen repository and avoids a whole-root copy. Five language-neutral cases passed against Python and Node's path implementations, including the exact library diagnostic and both refusal boundaries (20261229T191708667Z-28239-xdo1sx).


## Rendered contrast

The installed package was checked in Chromium after the actual drawing decoded and its toolbar received pointer hit tests. The probe samples screenshot pixels with the text painted and temporarily hidden to estimate visible foreground contrast against the real composited background. Eight language and drawing controls were measured in each of four cases. English desktop and German phone both passed in light and dark modes. The lowest sampled fifth-percentile ratio was 4.95:1, above the 4.5:1 threshold (20261229T193639189Z-76895-ddb340). This covers the sampled controls. It does not resolve every axe contrast item in the File menu and other layered surfaces.

The queued acceptance runs now include the rendered-contrast probe. The accessibility candidate acceptance is 20261229T193729653Z-79313-j6jww2 and the current-library candidate acceptance is 20261229T193737901Z-79640-fzapmu. They replaced the two passive acceptance waiters before either could acquire browser capacity. The candidate builds retained their original handles and queue positions.


The first staged candidate passed the axe check with zero violations in all four desktop and mobile drawing and File-menu states (20261229T194246873Z-95099-munyrp). The desktop select opened its controlled listbox, and the mobile File submenu again revealed the first and last of 25 enabled commands from the keyboard. The same candidate passed all four contrast cases. Its lowest measured ratio was 4.95:1. Rules that axe marked inconclusive outside the sampled controls remain outside these results. The full browser acceptance and newer library candidate are separate runs.
