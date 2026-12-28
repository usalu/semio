# BIM static local publication

BIM opts into static local storage in its site declaration. The contribution publisher uses the existing static-site packer on a separate staged copy, retains its split-asset manifest and route installers, then renders the existing localized loading page and checks its references. The CLI reports modern packing progress. The schema and publisher reject combining this mode with releaseAssets: the contribution publisher's independent relocation would otherwise leave the packer's embedded entry and part addresses stale.

The static packer splits standard wasm files over 20 MiB as well as managed compressed cores. The BIM variant entry reads VITE_SEMIO_PLUGIN; its site declaration and companion SVG paths resolve under the BIM owner. The declaration itself adds no endpoint environment overrides. Actual IndexedDB uses the modern semio-static-store; no older worker database adapter is introduced.

The site suite passed 36 tests in lightweight receipt 20261226T190408352Z-20925-a7vkxn. Its neutral vector and JSDOM check execute page and worker route installers, validate status and manifest, test local request routing with unavailable IndexedDB, cross-origin network fallback, and check relative, missing, and external HTML references. The existing packer suite passed seven tests including split compressed core verification, receipt 20261226T190427076Z-24196-25f8np. JSDOM has no IndexedDB; actual durable persistence requires the independent Chromium check owned by the parent.

The parent ran the actual entry CLI with the BIM declaration (9 files, 72,861 bytes) and independent Chromium continuity check, receipt 20261226T190441480Z-26922-mnp14i: raw HTTP backbone returned 404; the hosted page stored bytes offline, a separate worker read them, and reload/reopen retained the same bytes.

After URL-origin validation was tightened, the focused reference regression passed in receipt 20261226T190531013Z-35828-86trva.
