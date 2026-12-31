# Draw release source witnesses for selection and raster bounds

The native verifier compares all recorded Draw source rows, but it compares framework rows only when the release policy requires them. The canonical source roster from the earlier generated preview records the raster extent contract and both compositor modules. Those rows were present but could previously disagree with the workspace without triggering the release check. The prepared Draw query and browser-local selection modules also needed explicit membership requirements for the new selection behavior.

The native release now requires the prepared scene query, the pixel image extent contract and the native compositor and effect modules. The frontend release now requires the Canvas local selection module as well as the existing layer session and paint sources. Vite validation already compares every witnessed browser module with the workspace and now also rejects omission of the local selection file.

The regression was red in 20261230T173041857Z-94948-2zbrwe and all three source policy cases passed in 20261230T173054154Z-328-q2baub. The framework test independently changes each required compositor fingerprint and confirms the release verifier identifies the mismatched file. The previous native source roster supplies membership evidence only. A fresh release still requires its own separate producer receipts and full inventory verification.

At 17:31 UTC both producers were alive and waiting under swap pressure. Staging, browser acceptance and promotion continued to wait for their pinned inputs. The installed Pages manifest identifies a preview.

The browser-local inactive-matte regression reproduced phantom hits before the fix in 20261230T172951627Z-68784-e2n1qr. All 17 tests passed in 20261230T173151653Z-30912-vnwvyj, through host selection, hover and the actual context-target entry point. The activity index is keyed by the retained scene array and reused across pointer events.
