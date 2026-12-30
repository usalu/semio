# React distribution and Pages custody for the c44 cut

The approved source digest is `c44e416b9086ad41321dcd40d556faaac7eca72fa8df77882709d9fde3fa68c9`. The current native release log binds its compiler paths to `/Users/ueli/.l/3f08/c/c44e416b9086`. The host linkage probe with workspace package aliases pointed into that cut reports 2,024 modules and zero problems.

`repo ./📜️script.ts dev playground layout react release --signed-layout-fixture --source-cut=<digest>` is the declared Layout React release route for a named checkout cut. It owns Cargo preparation, component production, the private overlay and its signed browser fixture. The command accepts no separately staged guest path. The captured catalog is missing the Layout variant and Layout deployed entry, so the exact c44 file tree does not provide the generated catalog that route expects.

The static `build-local-site-layout-react-release` task uses an isolated managed local-site session. Both its producer and reader require the live release Original and the reader rejects a source cut. The general `repo run --source=snapshot --snapshot=<digest>` retry path leases the snapshot receipt of the same previous task and extra roots. It cannot adopt the separate c44 native capture.

## Guest and session

The installed release component is `0f810c89c2369cfd9ad5a5db780fc3344ec9748dd7c101cbf81e043305e7325d`. Its source manifest has 25,605 rows, of which 83 disagree with the c44 snapshot manifest. The differences include arrangement, page navigation and Preview trim. The tracked descriptor in c44 is also the older `9499f80beb4c6175f268d3b38df9a28d3b62d11205fde11e91c9b48df3d77419`. That descriptor can be replaced only as an output of fresh production, never in the captured source.

After assembly and optimization finish, the ticket's `stage-layout-catalog.ts stage-layout-release-session` task stages the normal release session against the published component. The staged session must name the Layout playground, the `s.layout.layout@1/*#editor` app and the `📏️layout` module, and it can be read under the existing managed session reader. Use that session as produced data when compiling the host source from the approved overlay. Read the fresh component's source rows against the immutable c44 snapshot using the existing `assertComponentCheckoutProvenanceV1` API. The ticket's `layout-release-provenance.mjs` additionally checks the component receipt, transpile binding, published descriptor and selected Runtime source witnesses.

## Pages publication

The site script is `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts`. Its current publisher accepts `publish --build <vite-output> --contribution '✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json' --variants layout --destination <candidate>`. Keep the candidate path short enough that its publication journal and nested module files meet the path limit. When packing must read from the exact retained source, its existing `publishSiteV1` API accepts the held source as `assetRoot`, the captured site declaration's parent as `siteRoot`, and the separately approved Vite output as `buildOutput`.

The site and contribution declarations, icon and poster are byte-identical between c44 and the live workspace. The publisher separately checks each package asset's size and digest against the component descriptor. Before accepting the candidate, compare its Layout receipt and descriptor pack with the current managed outputs. Stream-decode each delivered `.wasm.gz.bin` core and compare its digest with the managed optimized core. The published `.semio-site.json` pins the generated package file-by-file, and the smoke harness checks startup and the expected browser behavior.

The accepted candidate is installed through `promote --candidate <folder> --receipt-sha256 <.semio-site.json digest> --destination /Users/ueli/Documents/layout.semio-tech.com`. This reads the pinned candidate bytes and preserves the Pages checkout's `CNAME`, `README.md`, and Git metadata. The current native component is still building. No guest, site, or workspace metadata was written by this investigation.

## Release configuration closure

The captured Vite configuration in both c44 and `0f41a26f0644` imports the relative `📦️release.ts` module, which is absent in both snapshots. The local browser-entry graph validates source imports beneath the entry and therefore does not detect this Vite configuration seam. The live canonical module was present at 04:30:02 UTC.

The retained `2c55b073aa0c` checkout includes a monolithic Vite configuration and therefore avoids that missing sibling. Its browser graph has two unresolved export bindings and its renderer predates the Preview trim clip and World3d component preview. The snapshot cannot supply an equivalent Layout host.
