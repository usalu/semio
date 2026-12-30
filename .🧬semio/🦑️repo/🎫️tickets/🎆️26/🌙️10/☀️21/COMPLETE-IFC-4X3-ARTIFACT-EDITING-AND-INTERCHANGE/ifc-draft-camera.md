# Persisted local draft camera

An explicit local draft save captures five finite viewport values in the same revision as the IFC original and acknowledged edit commands. Reopening that revision recovers its axis view, orbit, zoom and pan. The camera is captured before storage begins, so changes during persistence do not silently alter the saved view. An IFC draft can still omit the optional camera and open in the initial orbit. The viewport values remain in browser-local draft storage and are not written into the IFC model or its edit history.

The existing connected camera applies the restored pose before its first scheduled render. The ordinary IFC4.3 and earlier-edition publication paths apply the same bound. The source-Blob fallback carries the same metadata alongside its chunks. The storage contract validates field names, finite values and projection bounds. The user can fit or choose another direction after opening a draft.

The original R314 package reopened the saved draft with the default Orbit instead of the saved Top view (`20261230T050837289Z-89079-kq4xgy`). The R317 combined candidate restores Top, the exact raster and the untouched IFC after a real reload. Chromium verified it with the existing local edit history and two-tab draft conflict tests (`20261230T051300210Z-1598-593e20`). In stock Firefox 162.0.1 the restored raster had SHA-256 `0e6b93390d183cf7f3d5634fd100b7e513f79fb301ea3b444d8e8ea068c0ae35` and the downloaded IFC matched the source (`20261230T051414551Z-5237-ccu8fx`). Independent Ajv and the capture owner agreed on camera acceptance and refusal (`20261230T051006500Z-93267-249ecq`). The R317 source install is complete and its full Pages regression sweep is running.

[R317 candidate](ifc-r317-release.md)

Browser tests verified that two IFC4 draft revisions reopen their own Front and Side camera and preserve the original IFC after each use (`20261230T051617861Z-11505-cmnmg9`). Independent schema and chunked-source encoding/cancellation passed 2 cases and 31 assertions (`20261230T051443401Z-6635-cktjla`).
