# R304 rebuilds fixed-reference history after structural changes

On the original IFC4.3 fixed-reference sweep, editing stations, deleting the occurrence, undoing the deletion and then undoing the station edit cleared the inspector’s native proof. The editor restored the correct export but kept the old body in the viewport. The recovery path recognized the separate point-by-distance station shape. Fixed-reference station changes update one different entity with typed endpoint slots 3 and 4.

R304 takes the candidate IDs from typed length edits and confirms the real record class in the staged native snapshot before marking geometry for rebuild. The browser test proves the deletion and restoration, an empty station proof cache, exact native source, and the original and edited canvas images after Undo and Redo. The focused set also runs straight and curved section history, draft, axis and swept disk radius regressions.

R304 is staged in the Pages checkout for the user’s commit and push. Its exact nine-asset manifest is `78bf87d67d510bffa344c8a7e8cc40acabe4a4e889365ed4e2ae6da5c8f036c8`, totaling 6,674,917 bytes.

| Evidence | Managed run |
| --- | --- |
| Chromium and stock Firefox reproduced R303 byte-correct Undo with a stale raster on the original buildingSMART fixture | `20261230T031358875Z-48704-s5qwst`, `20261230T031853742Z-64534-f5jugx` |
| One-path source plan and independent candidate strict type check | `748ad96fd98bf9e4ec9073fff6fbd7598e8f36389524c76d530000d1d9e302c5`, `20261230T031446218Z-51197-acsoj8` |
| Split package authentication and guarded dry run | `20261230T031452894Z-51575-yw0shl`, `20261230T031452894Z-51576-eg5sn8` |
| Pinned Chromium run, 18 cases and 93 assertions | `20261230T031459166Z-51900-h0ircb` |
| Pinned stock Firefox 162.0.1 exact fixed-reference station history | `20261230T031459166Z-51901-2e2ci4` |
| Stock Firefox 162.0.1 uncached Undo and Redo raster, exact IFC bytes and deletion/restoration | `20261230T031730630Z-60048-n8gkml` |
| Cold Chromium startup, five normal and five 4× CPU-throttled trials | `20261230T031817001Z-62564-d3qkl9` |
| Nine-asset size, largest worker 2,794,815 bytes | `20261230T031817006Z-62563-idxjs7` |
| Guarded install, strict ordinary source and byte-exact closure | `20261230T032130612Z-73453-hxj66t`, `20261230T032136473Z-73728-5gght0`, `20261230T032142470Z-74022-19tem2` |
| Chromium served the actual Pages checkout, covering cold chooser retry, 404 fallback and exact station history | `20261230T032451138Z-84029-egz683` |
| Stage and separately verified checkout inventory | `20261230T031520466Z-53159-udd4zh`, `20261230T031523540Z-53320-5bdg08` |

The local cold-start benchmark reached the first downloadable sample frame in a median of 254.6 ms from language selection at normal CPU speed and 394.5 ms with 4× CPU throttling. Each trial used a fresh Chromium context with its network cache disabled against a local server. These measurements cover the bundled sample.

R304 passed all 14 slices, 380 cases and 6,651 assertions across 253 registered files. Batch `20261230T032142469Z-74021-m2y9ae` and verifier `20261230T033102656Z-3763-9e560m`. R306 later succeeded the checkout. The shared release command reproduced every R304 asset and the original source-plan digest when tested against the same source preimage (`20261230T032101393Z-71989-f31iim`, `20261230T032112729Z-72472-97vris`, `20261230T032112729Z-72473-l1ctmq`).

[Fixed-reference authoring](ifc-r303-release.md) · [Earlier verified R302](ifc-r302-release.md) · [Production gates](ifc-production-gates.md)
