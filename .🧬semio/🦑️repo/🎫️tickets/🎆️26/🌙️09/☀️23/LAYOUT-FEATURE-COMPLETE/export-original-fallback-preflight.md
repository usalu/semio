# Export preflight for an unavailable image original

Every audited path that attempts a stored Original and then successfully substitutes a preview already records `layout.export.original-unavailable`. The English and German Blueprint report labels explicitly say that the Original was unavailable and the preview was used.

| Export path | Original read and preview behavior | Existing reporting |
| --- | --- | --- |
| Card image in PDF, SVG or PNG | The card asks for the qualified Original. On a refused read, it restores the preview asset via `reject_original_card_asset`. | `ExportCards::reject_original` records the affected link. `LayoutExportJob::losses` reports its filename and the existing warning. |
| Layout document package | In `OriginalPackage::advance`, a refused read with an available preview marks the Original unavailable and packages the retained preview. | `reject_original_package_link` adds the same warning. Without a preview, the read failure propagates. |
| Ordinary linked image frame in PDF, SVG or PNG | A populated preview is selected immediately. `requires_original_image` and the picker address qualify only links with an empty preview. If an ordinary no-preview Original read fails, the export refuses. A link marked missing paints a placeholder. | Preview-first painting does not make an Original availability claim. This policy can use a smaller preview even when the Original is available. The unavailable-original warning would misidentify that condition. |

The retained download publishes `inner.losses()` with the completed file. The mounted test `a_card_export_draws_the_stored_original_and_else_the_preview_with_a_warning` asserts a single Original read, the change in downloaded SVG when using a different preview, the warning and affected filename on failed Original reads, and an empty report when the Original is available. Sharp decoded its existing neutral fixture and independently verified that the two 2 × 2 PNGs are distinct red and blue sources (`20261227T083704576Z-48493-bim8rt`). The equality of their dimensions also demonstrates that the existing warning is triggered by availability, regardless of resolution. This audit inspected the mounted regression and ran the lightweight image witness. The native mounted suite was not rebuilt.

No new warning or production change was needed for the unavailable-original fallback. Ordinary image-frame preview resolution is a separate export condition. The frozen POC was untouched.
