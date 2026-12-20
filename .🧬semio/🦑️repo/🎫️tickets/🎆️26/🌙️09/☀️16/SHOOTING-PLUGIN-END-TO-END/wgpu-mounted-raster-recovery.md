# WGPU mounted raster recovery probe

Typed reads of g1-m11 through g1-m18 and g1-m20 returned the exact mounted-raster source path as missing. It was also absent from all five retained local cuts inspected and from read-only Git history. The live scene-interaction directory contains only its parent Rust source.

The Scenes pending-raster row and surface owners and their row-identity neutral fixture provide related custody primitives, but no complete equivalent for the five methods called by scene-interaction. No code was changed and no build was started.

The mounted adapter additionally needs a funded escape owner for valid escaped data URIs. The existing JSON token cursor emits bounded UTF-8 chunks; the existing paged UTF-8 append cursor can retain them incrementally but binds source and destination addresses across turns. An owned stable buffer and page owner must therefore survive until each append cursor closes. The decoded paged value must be transferred to the downstream decoder while preserving the original JSON allocation, token range and generation for cache identity. A neutral source fixture covers raw and escaped PNG/JPEG and escaped HTTPS and agrees with SQLite JSON.

The pending-raster surface now carries a decode continuation and controlled JSON error owner and exposes a paid roster close ladder; a row getter reports whether its parked child offer settled. The missing mounted-raster module and escaped output owner remain unfinished and uncompiled.

## Escaped URI owner draft

`🪣️pending-raster/🖼️escaped-source.rs` retains the authenticated source and token range, decodes into bounded paged UTF-8 through the existing token and append cursors, and exposes original-birth and original-control close delegation. It is not registered, compiled, or integrated into the surface yet. Its enclosing stable boxed surface and close driver must preserve the issuer and route the original close loan via `StepContext::with_native_retirement` and `NativeRetirementDecodeControl::with_original_close`; effect-only closure is insufficient for child cursors requiring original custody. The authored neutral JSON fixture was independently decoded through SQLite JSON. The pinned Rust toolchain lacks `rustfmt`, so no formatter or Rust build validation was run.

The escaped owner is now registered as a boxed surface child with original birth/control close forwarding, and can transfer a funded boxed paged URI. Its managed Rust build and cancellation tests remain outstanding. Two unregistered adapter children, `🧾️mounted-parser.rs` and `🪟️mounted-surface.rs`, implement roster and surface turns but require integration with the in-progress decoder and row coordinator before the WGPU scene-interaction module is complete.

The mounted adapter and helper children are now included by the scene-interaction module. They stage and retire source-bound rows, preserve escape decoding in paged storage, and attach its funded box before decoder advancement; teardown resolves an outstanding row before closing its surface. The fixture classifier compares contiguous and segmented data URI prefixes against `serde_json`, while independent Python and SQLite JSON agree on all four neutral fixture cases. Tree-sitter parsed the changed source files. These are syntax and oracle checks only; Rust compilation, full continuation and cancellation behavior, and end-to-end rendering remain unverified pending the lower decode module and the managed Rust run.

The roster birth now carries a paid source lease through four one-item phases and refuses changed partial-birth identities. The parser token cursor and metadata publish in separate bounded turns, with a neutral fixture-driven one-item regression authored. The browser original source derives from `canvas/renderer-work/stock.json` and issues the remaining stock through both original-caller frame worker sessions; the separate one-item camera bootstrap grant is not the frame Source stock. Parser continuation and failure escrow still require at least three simultaneous items; narrower turns leave that frontier unchanged. No global policy was changed.

## Pending original JSON error custody

The raster parser token step converts `JsonError` to a generic `ValueError` in order to attach the cursor receipt, losing the original escape/unicode syntax variant. Preserve the actual `JsonError` in its existing controlled failure owner and expose the exact failure receipt separately from the token/parser (including already-copied scratch and the parser failed flag); do not recompute the receipt from a previously published cursor turn. Add a language-neutral malformed escaped token case and compare its rejection with both serde_json and SQLite JSON, then verify paid retirement under interrupted or denied turns. This remains unimplemented pending the first WGPU compiler cut.

For the negative fixture, the wire value `[["layer","data:image/\qpng;base64,QQ=="]]` was rejected by Python `json.loads` as an invalid escape and by SQLite `json_valid` with `0`. It must remain a `JsonError::InvalidEscape` in the retained owner, including after any prior scalar progress.

## Pending per-image fallback audit

The raster-source schema admits arbitrary string keys, while the mounted offer has a fixed 256-byte host-plus-key capacity and rejects an empty layer. Verify empty and oversized keys remain per-image fallback instead of a whole-frame fault. The roster also knows each decoded escaped URI byte length before constructing paged output; values above the existing 2 MiB data-URI limit should be refused or skipped before materialization, preserving that established decoded limit and bounded work. These are post-cut follow-ups, not yet verified by native tests.

## Pending staged row identity audit

`OwnedMountedRasterRow::identity` currently checks only already-copied host/layer prefixes. A same-length host whose not-yet-copied suffix changes can be accepted as the old host. Bind the original immutable host allocation and length at admission, or preserve the full bounded host in a separately paid turn before continuing; treat replacement as stale and retire the original row under its owner. The layer is determined by the retained immutable roster plus source allocation, generation, and ordinal, so its continuation must remain tied to that tuple. Add a neutral case changing an uncopied suffix and assert denial, source replacement cleanup, and retry. This is a post-cut issue.

A separately generated 131,094-byte decoded `data:image/png;base64,` URI with a JSON-escaped slash was accepted identically by Python JSON and SQLite `json_extract`, independently confirming the intended over-65,536-byte wire case. The actual Rust paged owner has not yet been exercised against this case.

For the original-Source short-grant regression, issue a one-item frame turn to bind `roster_source`, then issue another one-item turn and assert the parser box, continuation, and failure slot remain unchanged with zero retained effects; retry the same Source with the full admitted grant and prove completion and paid close. The real browser source is backed by the authored 2,147,483,648-item operation stock, not by the camera-only one-item bootstrap constant. This regression remains to be implemented and run after the first cut.

The bounded roster handle now places its parser, partial source lease, and binding inside one funded box; initialization work is quoted as one plus the platform-specific slot byte size. Its independent SQLite credit oracle passed 30 assertions. The staged row now captures all bounded host and layer bytes in its original paid birth instead of accepting an unchecked suffix across turns; SQLite agreed with all 10 neutral identity cases, including host and layer suffix substitutions. Rust tests remain pending.

## Pending original-Source scheduling checks

The parser short-item gate does not move its continuation when fewer than three items remain, but it does not yet preflight the child work quote before paying the continuation move; an especially short-fuel turn can consume that move without advancing the child. Expose and admit the actual next roster/parser work demand before that move. When a global row belongs to a prior host that no longer appears in a replacement frame, cancel it through its saved full host and original issuer before taking the current surface-map borrow; simply waiting for the old host to render can stall the new frame. Original Source scheduling must also demonstrate that a foreign issuer waits until the owning issuer has settled and closed.
