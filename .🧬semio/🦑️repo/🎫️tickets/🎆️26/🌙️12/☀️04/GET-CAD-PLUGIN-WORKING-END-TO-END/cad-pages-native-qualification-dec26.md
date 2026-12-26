# Native CAD Pages packer qualification

The Pages checkout still selects release `3c5f0a81d422`. This round exercised the shared packer against separate fixtures and a disposable full CAD checkout. The deployed checkout was outside the publication tests.

## Shared packer and publisher

The CAD site now checks for the entry page, starter models, bridge, generated binding, component receipt, and all three component cores before staging. Each core accepts a raw WebAssembly file or its managed gzip counterpart. The wrapper allocates its own temporary directory and rejects source and checkout overlap.

The packer streams raw WebAssembly through gzip and splits existing compressed cores without recompressing them. Each part's address identifies its bytes. The browser validates the part's length and SHA-256 before caching it. Truncated and changed parts can be retried. CAD selects application-owned document storage, so the part loader leaves the shell's document and blob operations with the existing CAD stores.

The generic publisher and the existing CAD installer share an exclusive checkout lock covering recovery, staging and application. The generic installer installs the entry page last. A concurrent caller was refused without touching the checkout and was able to publish after the lock released.

- The focused packer and shared publisher suites passed 16 tests with 149 assertions in `20261226T152734917Z-88799-mvym0q`. The neutral packed-core fixture independently encoded and decoded gzip through the web compression API.
- The site registration and schema checks passed 18 tests with 183 assertions in `20261226T152413601Z-82684-c9r428`. A separate CLI run published a disposable fixture and preserved its supplied source directory. See [CAD packer admission](cad-pages-packer-admission.md).
- The seven Chrome static-site tests passed in `20261226T152838217Z-90500-41qhmc`. They compiled a raw split WASM fixture and a split precompressed core, tested document and blob reload, second-tab write protection, a deep link, and recovered from both a failed fetch and a wrong-body success response.

## Exact core and full application

The exact released CAD core yielded a 51,660,311-byte compressed payload in three native parts. The independent stream check reconstructed 338,981,155 decoded bytes with the released SHA-256 `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02`. A Chrome page compiled those bytes through the new loader in 1.15 seconds from local navigation in one run (`20261226T152911015Z-91735-ji8ogy`). This is a core-only timing.

The Vite-only build reused the verified frozen CAD browser sources and existing guest. The nested-capacity attempt failed with invalid ledger data. The retry invoked the existing bundle-only route through registered Bun and used its inner capacity grant, completing in `20261226T153002085Z-93304-op1hu0`. It used a short cache path because the ticket prefix would take several generated asset paths over 256 units. The qualification input adds the same licences and component receipt as the established CAD assembly.

The actual `static-site cad` command published 1,521 files and 110,940,141 bytes into the disposable checkout (`20261226T153140481Z-97242-x1w8p6`). Chrome opened the full app from that checkout with 15 objects. Box geometry updated on pointer movement and cleared on Escape. Commit, undo, redo and reload preserved exact object IDs (`20261226T153208272Z-98298-wqtgoz`).

A same-origin switch from release `3c5f0a81d422` to the initial native pack preserved all 16 exact objects from a browser-saved document. The new pack then committed a box and reopened all 17 exact objects (`20261226T153259620Z-581-6w5pqt`). The test proxy retained all prior versioned asset URLs during the switch.

The packer now scopes executable assets under a derived versioned directory, writes the split manifest and entry URLs with that prefix, and leaves CAD starter and document assets at their stable URLs. Its fixture covers URL rebasing, publication of a new release while the previous assets are still readable, retention of the previous release, retirement of an older release, and refusal to change an existing stable asset at the same URL. Three focused packer tests passed with 36 assertions (`20261226T153849806Z-13195-le0xy2`).

## Live-tab handover and checkout evidence

Chrome reproduced a failure when the new root page was blocked from redownloading unchanged parts (`20261226T155432321Z-48569-53gqb5`). The loader now keys versioned cache entries by the verified part digest, while the initial network request keeps its release-specific URL. A later tab can reuse unchanged bytes and an open tab retains access to its cached parts. The Chrome suite passed all eight cases in `20261226T155537839Z-50725-c1dph4`, including a two-release run where the new tab downloaded only changed parts and the old tab recompiled its original core with its part requests blocked.

The publisher now verifies all present files from the prior receipt before removing or replacing them. An edited root page or a retired file refuses publication. On initial admission all known files must be present. The verified baseline may pin the deployed release, and subsequent publications carry that pin until deliberately advancing it. The focused repeat-publication fixture independently validates the receipt with Ajv and reads the resulting HTML through parse5. Its red run was `20261226T155714511Z-54447-dsiu0u`; the combined green run passed 26 tests and 292 assertions in `20261226T155816737Z-56486-x5k4d5`.

The CAD baseline verifier matched 2,641 claimed files against the frozen active stage and pinned upstream commit `645c314275b5d6de5eeb24d978ae29e55e5510bb` (`20261226T155926925Z-58831-y09cq9`). The active release is `3c5f0a81d422` and the deployed release remains `b62e9e71c9b6`. The disposable mirror contains those bytes plus both protected root files, 2,643 total (`20261226T155935618Z-59227-w253e7`).

The installed rehearsal produced release `dedff8a47931` and retained both checkout closures (`20261226T155941914Z-59472-g02csz`). An independent verifier read all 3,761 new receipt files, checked all 2,641 claimed bytes in the original checkout, and confirmed 2,633 unchanged retained files, identical CNAME and README, and a 207-unit maximum checkout path (`20261226T160109740Z-63074-jyrjon`). On the same Chrome origin, the rehearsal directly served the previous active release’s entry dependencies and preserved all 16 saved CAD objects before adding and reopening a seventeenth (`20261226T160136039Z-64020-05k7am`). The browser proxy required old URLs to resolve in the new checkout itself after handover.

The shared installer validates all checkout and transaction paths before applying or recovering a journal, refusing non-directory ancestors. Eight installer regressions exercise files and symlinks in both install and recovery (`20261226T160003420Z-60336-t7wr4r`). The second CLI retry also incorporates a dedicated reservation of its staging directory. A transient missing helper import on the shared tree blocked its first attempt before any stage was written. The retry published `26539d530b6d` in `20261226T160223362Z-65864-62trhj` with the deployed pin carried from the first receipt. Independent verification found 3,760 exact receipt files and 2,632 unchanged retained files, including `b62e9e71c9b6` and `dedff8a47931`; it confirmed retirement of the superseded local `3c5f0a81d422` in the rehearsal only and unchanged CNAME and README (`20261226T160447888Z-71800-x6ydlx`).

The full Chrome handover from native release `dedff8a47931` to `26539d530b6d` also preserved 16 exact objects and saved and reopened 17 (`20261226T160552893Z-73990-6pzyhv`). The test proxy served three requests totaling 51,660,311 compressed program bytes on the first cold launch and zero part requests or bytes on the upgrade. This measurement is for two builds with unchanged core bytes and the same browser origin.

## Renderer qualification in progress

Chrome accepted inline `d 2.75` and produced a solid on the shared native candidate. The same candidate failed when using separate physical `d` and numeric input. Its compact Diameter button also rejected a trusted mouse click because `pointer-coarse:pointer-events-auto` let the underlying world surface take the hit. The shared source correction enables mouse input on the value button itself and keeps the surrounding overlay transparent to pointer events. The compact display now also preserves the command’s selected numeric value with visual and screen-reader state. The independent Window and tool-prompt suites passed all 39 tests (`20261226T162841353Z-41774-numo11`). A strict browser witness requires a real viewport pick, trusted Diameter click, and selected Diameter state. The strict physical-key path requires the same state before entering the number. See [Diameter pointer trace](sphere-diameter-pointer.md).

The active Vite-only qualification uses the previously verified guest and injects the current Window source at its normal module ID. The build refuses an overlay it never loads. The initial proposed REPL mapper change was withdrawn once the browser route was traced through the operating system descriptor host. The active keyboard cause is still being investigated. The physical-route trace is available in the active ticket. Its queued run was cancelled before launch in the interest of the remaining build and materials checks. The oldest unused frozen products were reclaimed for 349,224,960 bytes (`20261226T162044785Z-21894-obeq4i`). Host admission and dispatch friction is filed as repo blocker `g1-m16-936`. The five workers marked free were unavailable for dispatch: two were catching up with the replica, two lacked a fresh readiness record, and one had its readiness role disabled.

The Pages checkout itself still selects `3c5f0a81d422` and carries `b62e9e71c9b6`. Its root entry matches the verified frozen site byte for byte, and the shared publication receipt is absent (`20261226T163042136Z-46632-e6b5to`). The real checkout was outside every installation rehearsal. The Vite rebuild is still waiting for its host grant in `20261226T161347122Z-2263-1l80qs`; the independent materials and plane browser qualification is also queued.

## Remaining release qualification

The first versioned browser rehearsal stalled because Vite’s dynamic import preloader still requested flat CSS URLs. The release step now rebases those paths against its known build assets. The corrected CLI output completed as `9147b8944918` with 1,521 files and 110,945,936 bytes (`20261226T154345501Z-24877-2lamu1`). Chrome preserved all 16 exact objects from the old build, committed a box, and reopened all 17 exact objects on the same origin (`20261226T154813115Z-34396-8uuuin`).

 The ownership transition has passed on an exact disposable mirror. Applying it to the Pages checkout awaits a product-qualified build. See [portable adoption audit](cad-pages-portable-adoption-dec26.md).

The Mac fleet action for the construction-plane and layer-lock regressions stopped during input upload before worker execution. The available Windows and Linux workers were offline. Local native compiler storage still lacked admission for these tests. See [native integration dispatch](cad-native-integration-dispatch-dec26.md).
