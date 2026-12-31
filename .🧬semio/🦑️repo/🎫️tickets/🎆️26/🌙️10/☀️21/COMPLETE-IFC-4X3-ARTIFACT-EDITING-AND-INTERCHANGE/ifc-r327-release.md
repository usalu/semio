# R327 offline integrity and navigation recovery

The standalone editor now verifies the retained shell asset bytes before serving them. An oversized stream is refused after crossing the pinned decoded size. On a missing or damaged application asset the worker accepts and repairs only the exact pinned origin response. When a known cache survives a renewed installation, it revalidates retained entries and verifies replacements before writing them. Ordinary conditional and range requests go to the server.

After 2.5 seconds of waiting for navigation, an available verified index can reopen the shell and the worker cancels its pending network fetch. An evicted or invalid index leaves navigation waiting on the original connection. Immediate server errors retain the established offline fallback behavior. A deliberate origin 404 is preserved.

The two build paths authenticated ten files totaling 6,788,538 bytes under `1e80201c9152d0cc30e0f0886c0ce98663e36bbfdda2c877f9d156e5eb73f955`. The one-file ordinary source plan `8f90ebc5cce32197759c7e76c92304e4d9e079f64b1c70ed8ea9e49b7ec0e116` passed its dry run. The ordinary source was installed after the corrected exact R326 material tests passed (`20261230T071254429Z-43262-kv8yl0`) and its clean build authenticated against the composed release (`20261230T071303888Z-43554-u8vs4z`). R327 includes the R326 feature scope. The complete ordinary-source suite passed all 563 cases and 22,098 assertions across 326 files on the first attempt (`20261230T071303888Z-43553-nztasm`). The independent aggregate `20261230T072504139Z-89343-skmv2d` bound the suite to case manifest `29e6b10787077326e0d736d84db3d86d1f56122ed0f932534e3a6be0bf0270a4`.

The managed stage `20261230T072509041Z-89455-hvcnp8` installed the release in the local Pages checkout. The actual checkout inventory `20261230T072518034Z-89684-i7esxr` independently verified every byte. Actual-checkout Chromium passed retained cache recovery, stalled navigation, original IFC4 material precision and the IFC2X3 sharp beam at 320 px with keyboard focus and exact export, 4 cases and 37 assertions (`20261230T072518044Z-89685-r7ortk`).

| Evidence | Managed run |
| --- | --- |
| Exact R325 serves same-sized bytes damaged after cache activation | `20261230T065843476Z-7585-3ov347` |
| Pre-deadline candidate times out against an actually stalled origin | `20261230T070503200Z-24871-mgy5yk` |
| Two independent exact build outputs | `20261230T070650530Z-29468-j7rhxo` |
| Strict worker and guard dry run | `20261230T070538034Z-26382-p6v06c`, `20261230T070650519Z-29469-9ki8el` |
| AJV validates the language-neutral contract and refuses a changed expected outcome | `20261230T070650519Z-29470-rqopj4` |
| Exact Chromium corrupt-cache refusal, online repair, same-cache reinstall refusal and recovery, range handling, stalled navigation and cancellation, uncached origin, draft, scoped update and package controls | 6 cases and 45 assertions, `20261230T070752482Z-32162-xy5osb` |
| Actual system WebKit native earlier-edition area and volume edits, exact history, PNG-stable viewport and native IFC download | `20261230T070944577Z-37280-2ksnji` |
| Actual system WebKit draft restoration after origin interruption, edited bytes and exact Undo after explicitly reselecting English | `20261230T071912560Z-66300-04chw9` |
| Actual system WebKit module Worker provides both JSPI functions required by the managed shard bootstrap | `20261230T071800963Z-60176-cpdjtv` |
| Exact stock Firefox 162.0.1 origin-loss native draft restore, edited IFC and byte-exact Undo | `20261230T070659721Z-29840-t78ipj` |
| Exact controlled Chromium cache hit for 2,858,569-byte IFC edition Worker, ten measured responses per build | 3.05 ms prior median, 5.80 ms verified median, every response byte-exact, `20261230T070831630Z-34007-txpykg` |

An alternating eight-run Infra-Landscaping model-open comparison during concurrent regression execution measured 1,629.0 ms median on R326 and 1,768.5 ms on R327. All eight 2,348,837-byte native downloads matched the input. This small, load-sensitive run does not establish a model-open regression or prove equivalence. The individual controlled cache-hit comparison attributes 2.75 ms median to the new verification and response path. [Independent code review](offline-read-audit.md)

The system WebKit probe uses a nonpersistent WKWebView data store. Its offline reload initially reopened the explicit language chooser because the profile no longer supplied a persisted preference. After English was selected the expected committed draft and exact bytes reopened. Tab-local preference handling is undergoing separate browser verification.