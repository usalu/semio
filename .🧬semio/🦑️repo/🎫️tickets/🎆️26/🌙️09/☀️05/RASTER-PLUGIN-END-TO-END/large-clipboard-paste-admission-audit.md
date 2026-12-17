# Large Clipboard Paste Admission Audit

The 6181 public 512 × 512 run `20261213T113914854Z-38714-0q4gsr` copied 1,048,576 RGBA bytes to a 14,739-byte PNG in 906 ms. Its Paste was refused before Raster PNG input or import: `interactive-job.decoded-limit: decoded command contains 4097 items; maximum is 4096`. The following 150-second timeout is a wait for a layer after the rejected dispatch, not evidence that decoding or a funded grant stalled.

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏷️reserved/🦀️.rs` calls `bounded_json_items` in `begin_action` before action-wire advancement and the Raster builder. The counter in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` counts each array element; it counts `DslValue::Bytes` as one leaf. The intrinsic value already has `Bytes(Vec<u8>)`, and retained Pack decoding recognizes binary bytes.

A host-only switch to a binary Pack value is insufficient: the reserved action JSON writer canonicalizes `DslValue::Bytes` to a base64 string, while Raster paste currently requires an array of numeric values. `ClipboardPngInput` in `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/📥️decode/🦀️.rs` takes an identity-checked slice of those numbers, funds allocation and 1024-byte maximum copy batches, validates each octet, and hands its owned bytes to PNG ingress. Any end-to-end change must address the JSON representation, Raster parser, original length limits, funded ownership, cancellation and source identity together. Existing base64 PNG ingress may be reusable only after confirming its exact ownership and limits.

A meaningful regression should exercise the real reserved action admission and complete action wire through Raster with a PNG larger than 4096 bytes, compare all exported pixels to an independent decoder, and include rejection at declared wire limits and cancellation. A separate exact test should prove binary counts as a single decoded item without weakening array/object limits; the full action-wire test must additionally prove what representation Raster receives. No browser, build, or product edits were performed for this audit.

## Compact React Pack Carrier

The observed 14,739-byte clipboard payload must be one Pack value. The staged React invocation converts the two declared Raster PNG schemas from exact byte arrays in the workspace envelope to a Pack binary. Existing non-Raster clipboard schema carriers keep their behavior. The established native action JSON writer serializes this binary as standard padded base64 and the native Raster Paste worker consumes its exact size under the existing funded Base64 and PNG ingress.

The direct 14,739-byte browser carrier test was red against the original integer vectors in run `20261213T115116245Z-88061-4s16bp`. With staged compact carrier, all 38 renderer tests passed in `20261213T115116257Z-88062-54clsq`. This is a Pack boundary test. The next headed candidate is 6183, with the original 512² transparent-safe full-pixel reference and separate history fixtures.

## Compact action implementation

The two Raster PNG clipboard schemas now require a standard base64 string in the reserved JSON action wire. The pre-admission calculation checks encoded grouping and the exact decoded length against the mounted ceiling before the retained source text is moved into the existing bounded Base64Ingress; strict byte, padding and trailing-bit checks remain in that cursor. Its decoded owned Vec is transferred to PngIngress. Both ingress and PNG owners and their construction admissions participate in the funded close path. The old numeric-array ingress was removed.

The independent Buffer oracle passed all nine language-neutral wire cases, including deterministic 14,739-byte input and bad lengths, padding and type (run `20261213T115057684Z-87846-mgux91`). Current full Raster editor source passed wasm32-wasip2 metadata type-check against cached dependencies after final production edits (`20261213T115519349Z-90797-7b9cpd`). A source-extracted admission check executed natively with a minimal value shim (`20261213T115512082Z-90730-7w8ooq`); it is not a full editor or Wasm execution. A corresponding Wasm executable compiled, but its transpilation could not obtain the 2048 MB broker grant while higher priority work occupied capacity. Neither test establishes end-to-end rendering or decoding. The 6183 full component and headed 512² pixel comparison remain necessary.

## Mounted Carrier Result

The full 6183 React browser run `20261213T115527364Z-90881-9sk5m7` admitted and started the 14,739-byte clipboard Paste as operation 1664 after the Compact Pack change. Its worker then refused the field with `InvalidValue: the clipboard item has no PNG bytes` under the string-only parser. This replaced the 4,096-item failure and isolates the next boundary to the worker’s byte representation. The old diagnostic browser was stopped after recording the terminal fault. The next candidate admits native Pack Bytes alongside the established JSON base64 representation and transfers the original byte backing to the funded PNG decoder.

The separate direct browser actor lane also packs addressed invocations independently from the local actor bridge. Its staged fix shares the exact Raster PNG converter before both pack boundaries. Two direct decoder cases matched every byte of 14,739-byte input and a 250,000-byte request fit the tested envelope. The 262,144-byte input was refused by the existing complete-frame cap. The renderer and direct-carrier suites passed all 41 tests with staged sources in `20261213T120732207Z-65367-aa8i7m`. Real two-client collaboration remains a separate proof.

## Native byte handoff after 6183

The 6183 public large Paste reached operation 1664 but failed with `the clipboard item has no PNG bytes` (`20261213T115527364Z-90881-9sk5m7`). This disproved the earlier assumption that the native worker always sees the base64 JSON projection: the actual retained action contains `DslValue::Bytes`.

The new native path accepts the original byte vector and the established base64 JSON projection, while rejecting numeric arrays. After length validation, the direct path moves the original Vec into PngDecodeJob only in the funded construction callback, restores it if decoder construction rejects it, and does not allocate another byte vector. Existing Base64Ingress still owns and closes the text projection. A maintained native test covers a 14,739-byte source, denied work, original allocation identity, and funded close. It has not yet been executed. Live ingress metadata and the full editor against that metadata compiled for wasm32-wasip2 in `20261213T121010663Z-67079-wlb2xh` and `20261213T121037278Z-67350-qia65f`. The 6184 actual component and public workflow remain necessary.

## Verified Binary Handoff

Completed 6184 run `20261213T121841838Z-74931-pu3vej` matched captured compiler receipt `6fd87d2862a5bc5bc0ee7d92ce7b2e4fb87215221b8fc2f01b88c5c51092b611`, held raw Wasm, reproducible stripped guest and all four served assets. A freshly headed large public Paste used the compact carrier, completed without native fault in 2,198 ms and matched every exported 512×512 RGBA byte before and after Undo. Separate headed cases passed exact 7×5 Copy/Cut/keyboard Paste and fresh archive reopen, plus addressed incoming 6×4 PNG Paste with Undo and Redo. The test originally supplied the compact carrier at the isolated browser boundary. Live React modules were then updated and verified over HTTP on 6184. All 41 maintained tests passed against live source in `20261213T122437997Z-78241-56zrvr`, including the direct actor request frame round trip and its preserved size limit.

The full two-client Hub setup is still pending. The completed carrier test establishes exact AppCommand bytes through the direct actor request codec.

## Verified Live Application Path

After the compact carrier was installed in the live React modules, another headed 6184 workflow passed without a staged carrier override. It copied all 1,048,576 RGBA bytes through a 14,739-byte clipboard PNG in 934 ms, applied Paste in 2,231 ms, and independently verified the full rendered PNG before and after Undo. Native terminal had no fault. Run `20261213T122450302Z-78416-oosmby`.

## Public Cancellation

Headed normal React 6184 run `20261213T122652425Z-79789-ekb4ew` exited zero. The visible Paste task was cancelled, its original task ID left the list, no pasted layer appeared, and an independent decode of the exported PNG matched all original RGBA bytes. The entire cancellation verification, including export, took 9,061 ms. A subsequent Paste applied in 2,349 ms and Undo removed its layer. The same 512 × 512 fixture produced a 14,739-byte clipboard PNG.

## Clipboard PNG Larger Than The AppCommand Frame

Headed normal React 6184 rerun `20261213T135419039Z-87513-hhqy87` used a deterministic 320 × 320 external PNG carrying 351,278 bytes. Independent Sharp decode matched the complete source fixture. The public clipboard MIME event took precedence over the retained workspace Copy, pasted a centered editable layer into the current 512 × 512 document and completed operation 1984 without a native fault. The independently decoded complete exported pixels matched the expected result, Undo restored the exact baseline, and Redo restored the exact pasted image. The workstation clipboard was protected by the isolated event fixture.

The applied input exceeds the signed direct-actor 256 KiB complete-frame limit. This run establishes normal React local-document behavior. It does not instrument actual ingress page count, type or order. The direct-actor route and live two-client transport have separate evidence requirements. The first run timed out while clicking the already-active Artifact tab, before any clipboard input. The rerun recognized the active panel and visible layers before continuing.
