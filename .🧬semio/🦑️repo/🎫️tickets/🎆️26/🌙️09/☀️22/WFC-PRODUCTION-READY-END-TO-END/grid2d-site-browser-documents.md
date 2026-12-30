# WFC browser document publication

The shell starts and binds its browser document library only when `VITE_S_BROWSER_STORE` is `1` and the selected data directory is absent, `/@browser`, or below it. The startup path creates or reloads a schema-matched stored archive, claims its writer, selects an editor or viewer, binds its persistence, and renders `BrowserSaveStateV1` and the handover control. The prior pinned candidate contains neither the browser-store flag nor the save-state marker, and both browser engines reached the shell without the indicator.

The shared site schema now offers `browserDocuments`; WFC explicitly opts in for the one bundle shared by its five routes. The distribution build derives `VITE_S_BROWSER_STORE=1`, `VITE_S_DATA_DIR=/@browser`, and `S_DATA_DIR=/@browser` from that declaration for site builds. Undeclared sites and local bundles retain their previous configuration. This is separate from `staticLocalStorage`, which controls static backbone/blob packaging. The WFC source defines editor and viewer factories for all five models; this source inventory alone does not establish their packaged behavior.

The neutral fixture exercises opted-in, false and absent declarations; Ajv supplies an independent boolean-schema oracle. A real Vite build verifies both dynamic and direct environment reads, including the static site's `/semio` baseline (repo run `20261228T021822917Z-17855-qcbm04`, one test and nine assertions). The earlier red run `20261228T021502731Z-10796-pny97g` preceded the implementation; `20261228T021615862Z-13865-670mk6` and `20261228T021653362Z-15063-rfg7mc` exposed fixture entry and baseline expectation errors, subsequently corrected.

A fresh canonical browser build must capture these files and generate a new receipt; the earlier candidate and any source cut predating the change cannot be credited with it. Run the pinned local-reopen/import and two-tab probes and all-route acceptance against that new package before concluding persistence or handover works. No browser was launched during this source work.

The WFC site suite also passed all five cases, including schema validation and all-route selection (`20261228T021902375Z-19293-ycobfd`). The focused repository typecheck was cancelled because its compiler requested 8,448 MB while the capacity gate could supply at most 4,468 MB (`20261228T021911499Z-19655-susuzd`).

The final focused rerun after guarding the output chunk passed all nine assertions (`20261228T022027476Z-22129-ujtgdy`).
