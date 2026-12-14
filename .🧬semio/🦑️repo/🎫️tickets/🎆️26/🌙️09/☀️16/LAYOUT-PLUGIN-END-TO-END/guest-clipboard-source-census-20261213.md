# Guest and clipboard source census

The managed light Bun source walker measured live crate entry closures, including the unregistered edge factory/job. The supplied baseline source limits were 262144 bytes, 32 files and 4000 active lines. All six observed closures are under those limits.

| Crate | Configuration | Bytes | Files | Active lines |
| --- | --- | ---: | ---: | ---: |
| Layout artifact | production | 179077 | 8 | 1822 |
| Layout artifact | test | 193646 | 16 | 2179 |
| Layout editor | production | 207905 | 13 | 2459 |
| Layout editor | test | 253772 | 31 | 2990 |
| Clipboard producer | production | 37502 | 1 | 535 |
| Clipboard producer | test | 65413 | 3 | 893 |

The editor test closure is closest: 8372 bytes and one file below the supplied ceilings. Its explicit testkit feature did not change this census. The same values were observed for wasm32/unknown/wasm and aarch64/macos/unix; native also supplied unix. Test configurations added test, and the extra editor runs added feature="testkit". These explicit cfgs do not include Cargo-resolved transitive feature sets or generated inputs and are not Cargo admission. Other compiler configurations can select more files.

Representative runs: wasm artifact production 20261213T102906574Z-95211-3au15n, test 20261213T102906576Z-95210-k6sdif; wasm editor production 20261213T102842132Z-94895-vp5fhi, test 20261213T102842132Z-94894-hyhiqx; wasm clipboard production 20261213T102842132Z-94896-7dh1la, test 20261213T102842133Z-94893-7o9zol. Native artifact production 20261213T102941631Z-95424-p4yiyn, test 20261213T102941631Z-95423-jsczef; native editor production 20261213T102941631Z-95428-zeel2m, test 20261213T102941631Z-95426-x2rpig; native clipboard production 20261213T102941631Z-95425-b8cr94, test 20261213T102941631Z-95427-e1niae. Editor testkit: wasm 20261213T103032693Z-96064-lnakxh and native 20261213T103032693Z-96063-8uzobn.

An initial artifact test census using only the Layout directory as its allowed root refused a real cross-framework test path; rerunning with the repository root produced the results above. No production decomposition or Rust compilation was performed in this census.

## Post-relink census

Managed light run `20261213T121218141Z-61873-e7vlg9` applied the same source walker sequentially to eight live crate entries. Native aarch64/macOS/unix and wasm32/unknown/wasm produced identical totals; test adds `test`, and testkit adds `test` plus `feature="testkit"` and produced the same totals as test. Values are bytes / files / active lines; parentheses show remaining byte and file headroom against 262,144 / 32. Negative file headroom is a breach for that exact selected cfg.

| Package | Production | Test and testkit |
| --- | --- | --- |
| editor | 207,905 / 13 / 2,459 (+54,239 / +19) | 253,772 / 31 / 2,990 (+8,372 / +1) |
| editor-commands | 221,144 / 35 / 3,666 (+41,000 / **−3**) | 227,283 / 38 / 3,771 (+34,861 / **−6**) |
| I/O | 233,233 / 29 / 2,184 (+28,911 / +3) | 239,913 / 33 / 2,211 (+22,231 / **−1**) |
| mutations | 253,432 / 23 / 2,001 (+8,712 / +9) | 253,432 / 23 / 2,002 (+8,712 / +9) |
| mutations-content | 104,622 / 25 / 1,541 (+157,522 / +7) | 104,622 / 25 / 1,554 (+157,522 / +7) |
| mutations-fields | 184,584 / 16 / 2,073 (+77,560 / +16) | same |
| mutations-decisions | 234,731 / 21 / 1,765 (+27,413 / +11) | 235,416 / 22 / 1,769 (+26,728 / +10) |
| diff | 250,814 / 26 / 2,885 (+11,330 / +6) | 258,391 / 29 / 2,940 (+3,753 / +3) |

Repository `⚡️caching/🔣️policy.json` declares the stated default and no unit override for these Layout packages; their manifests have no tighter `package.metadata.semio.rust-source-boundary`. Admission matches manifest, package, target and kind, uses the real compiler cfg and features, and counts generated inputs as well. This census supplies explicit cfg only and resolves generated inputs to undefined, so it is not the selected Cargo unit graph or proof that a particular invocation reaches a crate. Included non-Rust source inputs are counted: I/O's protocol and grammar, the mutation protocol and grammar, diff's nullable fixture and protocol/grammar, and editor fixtures. Native 0020 admitted Layout diff at unit 720/1033 and diff-plan at 721, then refused the older editor closure at 722 for 269,991 bytes; it did not reach editor-commands.

The existing commands-2 owner measured 77,991 bytes / 27 files production (`20261213T121444342Z-63459-pnmmlg`) and 87,228 / 30 test (`20261213T121453859Z-63501-815pza`). A possible production repair is a domain-owned window-action crate mounting the existing set-window-option, zoom-to-page and zoom-to-selection modules, reusing commands-2 config/faults and reexporting their existing module identities through commands. This removes three production files from editor-commands, reaching 32 in the measured cfg; it does not fix that crate's measured test count of 38. Moving the same modules into commands-2 would put its measured test closure at 33, so that is not a complete split. No source was changed or compiled for this census.

## Window-action ownership split

The requested production split now mounts those three existing sources under the new `✏️editor/🪟️window-actions` owner and reexports the same public modules from commands; the existing handlers and command type definitions were not copied. Commands-3 had room (test 5,717 bytes / 7 files, run `20261213T121548363Z-63890-37b39j`) but is explicitly an export-command owner, so window actions were not assigned there. Workspace membership and the commands path dependency were added; Python `tomllib` run `20261213T121748314Z-64647-4iam1r` checked exact package identity, path, workspace membership, and absence of a direct commands-2 reverse dependency.

Post-split source census `20261213T121736385Z-64577-7uznnm`: editor-commands production is **217,879 bytes / 32 files / 3,596 lines** and its test closure is **224,018 / 35 / 3,701**. Window-actions is **3,637 / 4 / 78** under both production and test. Native and wasm cfg totals match. Production now meets the 32-file cap with no file headroom; test still exceeds it by three files and requires a separate owner split before that unit can be admitted. These are explicit-cfg source measurements, not Cargo admission or compilation. The Layout workspace `Cargo.lock` did not yet contain the new package at inspection and must be reconciled by the managed Cargo preparation owner before a locked build.

The three commands test-only files are patch-page drawing-artboard, patch-page controls and patch-frame inherited tests. A coherent further candidate is a page-command owner mounting `patch-page` with its drawing/artboard modules and their tests, reusing commands-2 config/faults and reexporting the command: the measured commands closure would lose three production and two test-only files, resulting in 29 production / 30 test. This is a source-topology estimate, not a measured post-split admission.

The I/O test-only files are STEP frame geometry, STEP background geometry, PDF marked text and PDF path tests. Extracting a genuine typed STEP background-geometry owner with its existing private test could remove the one excess I/O test file as part of a real module boundary; its current `pub(super)` API requires a deliberate cross-crate interface. Do not copy the implementation or omit the private test to meet the cap. No such extraction has been made.

## Page-patch ownership split

After Native 0023 sealed its cut, the existing `🎮️commands/🧵️patch-page` implementation, its drawing/artboard modules and their private tests were mounted by a new `✏️editor/📄️page-command` crate. The commands facade reexports the same `patch_page` path, and the new crate reuses commands-2 config and faults. The two test fixture paths were adjusted for the new manifest; no command implementation was copied. The workspace member and commands path dependency were added.

Post-split census `20261213T122446238Z-68895-w6hpyp`: commands production **206,988 bytes / 29 files / 3,412 lines**, test **210,743 / 30 / 3,505**; page-command production **11,208 / 4 / 192**, test **13,630 / 6 / 204**. Explicit native and wasm cfg totals match, with no generated outputs supplied to the walker. `20261213T122508593Z-69533-ag83ci` independently parsed the TOML and checked workspace, package and three fixture paths. Existing portable `verifyPageDrawing` passed in `20261213T122455760Z-69218-w9fxvw`; it does not compile or exercise this Rust owner. The page-command package must be added to the workspace lock by normal managed Cargo preparation; the Rust private tests and exact Cargo graph remain pending the shared compiler lane.

## STEP background geometry ownership split

The actual STEP background geometry source and its private Three.js-derived curve witness now belong to `semio-s-artifact-layout-layout-io-step-background-geometry`, with I/O depending on that owner. The implementation and sampling behavior are unchanged; the cross-crate interface exposes the existing primitive-array operations. Its original fixture path was adjusted for its own manifest. Managed source census `20261213T122708233Z-70956-2henez` measured I/O production **230,092 bytes / 28 files / 2,170 lines** and test **235,571 / 31 / 2,192**; the geometry owner production **3,125 / 1 / 14** and test **4,261 / 2 / 19**. Explicit native and wasm cfgs agree, with generated output unresolved. The I/O test closure is now one file below the cap.

Python TOML/path check `20261213T122723783Z-71212-q1cgwu` verified the workspace member, direct dependency and independent witness paths. Existing portable `verifyBackgroundGeometry` passed in `20261213T122712955Z-71005-nzkwt3`; it does not execute this Rust owner. Managed Cargo preparation must reconcile the new package into the workspace lock, and the Rust curve witness remains uncompiled and unrun.
