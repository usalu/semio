# Browser acceptance preflight

Read-only review; commands below were not run. Set `T` to this ticket’s `site` directory, `S` to the freshly assembled site, and `O` to the ticket root’s `🗑️generated/site/acceptance` output directory. Run from the repository root with unique ports and a running server for touch.

```sh
repo tools exec --light python -- -I "$T/tests/release-smoke.py" "$S" --require-stdio --channel 27
SEMIO_VERIFY_STDIO=1 repo tools exec --light node -- "$T/offline.mjs" "$S" both "$O/offline-chromium" 60 chromium 7325 network
SEMIO_VERIFY_STDIO=1 repo tools exec --light node -- "$T/offline.mjs" "$S" both "$O/offline-firefox" 60 firefox 7330 disconnect
repo tools exec --light node -- "$T/map-edit-reopen.mjs" "$S" 7360
repo tools exec --light node -- "$T/map-reopen.mjs" "$S" 7359 900
repo tools exec --light node -- "$T/export.mjs" "$S" "$O/exports" 7336
repo tools exec --light python -- -I "$T/serve.py" "$S" 7340
repo tools exec --light node -- "$T/touch.mjs" http://localhost:7340 map "$O/touch-map" 4
repo tools exec --light node -- "$T/touch.mjs" http://localhost:7340 terrain "$O/touch-terrain" 4
```

Run the server in a separate managed session and stop it after touch. The strict HTTP gate checks descriptor channel/version and product files, not runtime registration. `SEMIO_VERIFY_STDIO=1` additionally waits for both component manifests and compressed cores in the service-worker cache; it proves cache presence, not successful Stdio activation or registration. Import, saved-document and export assertions exercise GIS user flows but do not identify which Stdio document kinds or channels are registered. No inspected browser runner directly asserts Stdio runtime registration or opens a Stdio-owned document. For standalone Stdio editing, separate family components such as Stdio Text and Stdio CAD own the document editors. The GIS routes own their import and export commands and call linked format libraries. The Extensions marketplace can distinguish a catalog entry from a loaded plugin, but that status does not establish document registration. A separate Stdio family acceptance run would need its declared component and an actual document of the family kind. The map edit runner, terrain export comparison, offline and touch checks must be run against the same freshly assembled release; previous results are not fresh evidence.
