# Draw mobile touch reload acceptance

The production mobile journey already checked a trusted two-finger pinch and a later one-contact rectangle. It stopped after proving undo. The journey now redoes the edit, compares the full authored layer records, flushes the actual save barrier, reloads the same app, and requires the exact geometry and PNG export pixels to survive. On cold start and reload it verifies the observed release manifest and executable entry bytes. The drawing check still distinguishes two trusted pinch contacts from the single trusted edit contact and preserves the reference layer.

The neutral persistence fixture uses an independent PNG encode and decode, and checks changed geometry, image dimensions, pixels, and release identity. The touch, keyboard, pen, pressure and tab oracles passed 20 tests in 20261230T183044258Z-37155-u2x15l. The pinned preflight also passed in 20261230T182918869Z-52641-o59hiq. These are acceptance contract tests. The production Chromium journey still needs the actual build, and the Chromium touch context is an emulated device.

The existing acceptance observer loads the updated mobile journey when it launches the browser command. No producer or observer was restarted for this change. The current native-cache inspection found a core and older source receipts but no Vite source witness, so the cached paths did not constitute a fresh production candidate.

A byte-level recheck of the cached native source witness found 23 changed required sources and 4 absent required sources out of 30. The canonical frontend cache still lacked its source witness. This confirms these cached outputs cannot establish the current build.

The mounted pen/touch regression reproduced a lost pen move when a new palm touched the canvas after pen takeover. A second case reproduced a reused touch ID remaining suppressed after the prior contact ended outside capture. Both cases and the existing mounted baseline passed the focused host suite in 20261230T183102051Z-52625-sknl20. The release requires current provenance for both the canvas renderer and gesture recognizer; the source policy contract passed in 20261230T183213611Z-25658-gcfohg.

The full pen and touch regression passed 72 tests across four suites in 20261230T183210103Z-22600-3odkte. The mounted cases include a touch release outside the canvas and browser pointer-ID reuse with no observed release.
