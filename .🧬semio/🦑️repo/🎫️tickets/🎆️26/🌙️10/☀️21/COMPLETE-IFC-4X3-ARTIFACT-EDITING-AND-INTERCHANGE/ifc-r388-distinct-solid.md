# Native preview source reuse across distinct IFC solids

The fixture contains two separately authored AdvancedBreps, two representation maps and independent occurrence placements. R387 parsed the source nine times for the placed preview. WebIFC resolved the two mapped occurrences to the expected item identifiers independently. The regression and oracle ran in `20270101T072246998Z-22438-fqv8t1`.

The R388 candidate builds each proof family's bounded literal and entity indexes at most once per preview request. The proved geometry and styling remain specific to each representation, and placement and orientation are resolved per occurrence. Each proof still reads original STEP coordinates and enforces its existing source, entity, value and geometry limits. Cancellation during preparation rejects the complete preview request.

The focused tests verify both placed occurrences, both native type representations, progress accounting no greater than five source passes per preview, cancellation and WebIFC mapping identity. Four cases and nine assertions passed in `20270101T072441241Z-40764-f5dd4h`. Strict TypeScript passed the five-path overlay with the ordinary application entrypoints in `20270101T072448674Z-41651-w6ru5c`. The source plan is `223647ec5c6e87b9044796e8971f9389692b0512c4a44838ce1c794328eda3bc`. The two independent package builds are queued in `20270101T072457764Z-43120-s2870d`.

[R387 local release](ifc-r387-physical-release.md)

The independent builds produced matching ten-asset packages totaling 7,070,579 bytes (`20270101T072457764Z-43120-s2870d`). Authenticated candidate manifest `c243b1ebf85ef35460cbaa48379e7d43a394fd921e4a045ccb62053b0918f9c7` (`20270101T072658239Z-57884-qz9qs2`).

Focused release qualification passed seven cases and 29 assertions across native, Chromium and WebKit slices. Chromium also verified the indexed-texture journey. Receipt `20270101T072747073Z-62340-b39j95`, registry `08229c4f92d55ed122addd5a3f00fc33f76fe626fd0e0ebc20a2ef077567737c`. Read-only publication preflight passed in `20270101T072934176Z-68607-182v1h`.

The installed ordinary source reproduced the candidate and the owner staged the exact package in [the Pages checkout](/Users/ueli/Documents/ifc.semio-tech.com). Release receipt `20270101T072948446Z-69469-4t87wl`, source receipt `0db0c3664eb416a1212053a6f64e1d418aaf479c1e648b60c2e1bdaf17de15a4`, Pages receipt `bb8c5551a2ed8e618b2827f7449d518419945758c477c2f8430a569c8e9a2898`. The same receipt finished successfully after two physical Chromium cases and 14 assertions for distinct solids and PnIndex textures.

Independent physical inventory verified ten assets and 7,070,579 bytes in `20270101T073121170Z-76617-ojn86v`. The four native cases also passed from the installed ordinary implementation without an overlay in `20270101T073121191Z-76618-u5t1rz`.

IfcOpenShell 0.8.4 independently found two distinct native shell owners, zero IFC4X3_ADD2 EXPRESS violations, and volume 32 source units for each solid. Receipt `20270101T073045198Z-73604-ay8239`.
