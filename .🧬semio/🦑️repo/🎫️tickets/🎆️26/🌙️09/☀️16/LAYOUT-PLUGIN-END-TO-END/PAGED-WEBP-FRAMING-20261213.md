# Paged WebP framing

The existing live lossless WebP RIFF framing cursor now accepts ByteReadSource, preserving its existing contiguous payload accessor and reporting validated source-relative payload offsets for paged sources. The same framing checks apply, including odd-length final padding read through the paged source. No app, common image decoder, or WebP owned-decoder route was mounted.

Changed files under 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/📦️container: 🦀️.rs, 🧪️tests.rs, paged-webp.json. The neutral 4,134-byte VP8L image crosses the paged source boundary; macOS sips independently decoded it to the existing reference 4-by-1 RGB row. The Rust test exercises both original valid padding and a corrupt pad with 64-unit turns; it is unrun because the dependency image is absent. Rustfmt parsed the files but --check returned 1 for formatting differences.

This is not full paged WebP decoding or paged ownership. OwnedWebpPrelude and the VP8L bit, Huffman and output stages still bind contiguous slices. OwnedWebpJob admission and multiple phase handoffs quote more than 64 work. Those need redesign, along with paid source custody and retirement, before a genuine paged WebP route can be mounted.

## Prelude source primitives

The production VP8L bit, header, transform-tag and entropy-prefix cursors now accept the same ByteReadSource abstraction as RIFF framing while retaining their slice defaults. A neutral source-range fixture exercises the header across a page seam and verifies transform/prefix primitives under 64-work turns. Existing owned WebP admission now charges two fixed work units for its two metadata transitions while reporting the complete independent copy-byte receipt; the existing owned decoder fixture checks refusal at one work unit and admission under 64.

Changed files under 🧬️vp8l: 🦀️.rs, 🧪️tests.rs, 🎨transforms/🧾️tag/🦀️.rs, 🎨entropy/🧾️prefix/🦀️.rs, 🎞️job/🧳️owned-decoder/🦀️.rs and 🎞️job/🧪️tests.rs. Rustfmt parsed the files but --check reports formatting differences; the owner tests and Cargo have not run.

OwnedWebpPrelude itself still owns Vec bytes and reconstructs WebpPreludeJob with slice payloads. Paged ownership requires refactoring that owner to retain source-relative payload ranges and rebind saved child states without references to temporary range values. Other WebP phase handoffs also retain work quotes above 64. This is a necessary shared source-read step, not a completed paged prelude or a mounted decoder.

## Owned source-relative prelude

The existing Vec-owned prelude now advances through a shared source-relative PreludeState, rebinding each real RIFF, header, transform and entropy cursor to validated source ranges for one turn. OwnedPagedWebpPrelude admits an untouched controlled PagedBytes donor, uses the same prelude state, preserves the exact page owner through completion, and exposes paid transfer or cancellation retirement. The existing slice-facing WebpPreludeJob remains available. Fixed state and source-frame transfers quote copy bytes separately from bounded Work.

Changed 🎞️job/🦀️.rs, 🎞️job/📥️owned-prelude/🦀️.rs, 🎞️job/🧪️tests.rs and generic state bind/capture methods in the previously listed container/header/transform/prefix files. The new neutral fixture test compares Vec and paged prelude outcomes, verifies donor pointer on denial and transfer, and drives completion and cancellation retirement under 64-work turns. macOS sips independently decoded the underlying VP8L fixture in the prior framing check. Rustfmt parsed the files but --check reports formatting differences; Cargo and the owner tests have not run.

This completes a reusable prelude owner boundary only. WebP Huffman/output phases still consume contiguous input and their phase handoffs need separate bounded-work ownership before any full paged route can mount.

## Huffman description source range

The existing production HuffmanDescription and DescriptionState now accept ByteReadSource, as do the actual prefix-dispatch, simple-code, normal-prelude and normal-roster cursors they drive. Existing slice callers retain their default types. A neutral source-range fixture wraps the previously system-decoded VP8L payload across a page boundary and compares paged versus slice frontier, denied checkpoint behavior, roster and ending bit through the same parser. Its turns use generous work grants because current Huffman owner and table construction quote more than 64 units.

Changed files under 🧬️vp8l: 🎼️huffman/🧾️dispatch/🦀️.rs, 🧾️simple/🦀️.rs, 🧾️normal/🦀️.rs, 🧾️normal/📋️roster/🦀️.rs, 🧾️description/🦀️.rs, 🎞️job/🧪️tests.rs and 📦️container/paged-webp.json. Rustfmt parsed the changes but --check reports formatting differences; the tests and Cargo have not run.

OwnedHuffmanSet and OwnedHuffmanDescription still hold and transfer contiguous Vec source buffers; neither accepts the paged prelude donor yet. Their metadata and table handoffs also retain work demands exceeding 64. No full paged WebP route has been mounted.

## Owned Huffman source custody

OwnedHuffmanSet and OwnedHuffmanDescription now accept an owned immutable-source interface. The default Vec path remains, and ControlledRetirement<PagedBytes<N>> supplies only an untouched original source. The paged source returned by OwnedPagedWebpPrelude can therefore move directly into the same owned five-table parser and is returned unchanged on successful finish or after child recovery and abandon. Fixed source, roster and table handoffs quote full copy bytes separately from one to three Work units.

Changed 🎼️huffman/🧾️description/🦀️.rs, 🎞️job/🌳️tables/🦀️.rs and 🎞️job/🧪️tests.rs under 🧬️vp8l. A neutral fixture test covers the prelude-to-set donor, failed and malformed admission, donor pointer, fixed handoffs, all five descriptions, completed source transfer and active-child abandon. This reuses the previously system-decoded VP8L image. Parser/table-building turns still have quotes above 64 and the fixture deliberately supplies their quoted larger work; the complete route is not yet a 64-work decoder. Full decoder output phases still require contiguous input, and generic paged cancellation must recover and abandon before independently retiring the returned donor.

Rustfmt parsed the changes but --check reports formatting differences; the owner fixture and Cargo remain unrun.

## Huffman parser work boundaries

DescriptionState now quotes actual phase-specific work rather than applying the normal-prelude metadata size to every dispatch and parser turn. NormalPreludeCursor quotes 20 work units for its 19-entry fixed initialization and placement, independently of its full copy-byte receipt. The paged prelude-to-owned-set fixture checks zero-progress denial and accepted work at 3, 4 and 22 units, reaching the normal-code start. A Python bit read independently confirmed that the fixture selects normal code at bit 47.

Changed 🎼️huffman/🧾️description/🦀️.rs, 🎼️huffman/🧾️normal/🦀️.rs and its 🧪️tests.rs, and 🎞️job/🧪️tests.rs. Rustfmt parsed the files but --check reports formatting differences; Rust owner tests remain unrun. The next actual over-64 boundary is Vp8lHuffman admission, which zeroes a large fixed ordered-symbol array and needs staged storage rather than a reduced quote.

## Bounded Huffman table birth

Vp8lHuffman no longer eagerly zeroes all 2,328 ordered-symbol slots. The inline slots use MaybeUninit and the active alphabet is initialized in turns of at most 31 slots and 32 work units before parsing. A ready-state and alphabet-range guard precedes the single unsafe initialized-slot read. Fixed control-array admission charges 32 work while preserving the full copy-byte quote; table detach and fixed meta-table retirement separately report their copy receipts. The existing Vec and paged source paths share this table.

Changed 🎼️huffman/🦀️.rs and 🧪️tests.rs, 🎼️huffman/🧾️description/🦀️.rs, 🎞️job/🧪️tests.rs and 📦️container/paged-webp.json under 🧬️vp8l. The exact paged prelude-to-five-table fixture now asserts each quoted and performed turn fits 64 work. A separate owner test checks admission denial and bounded initialization frontier. Python independently calculated the 2,328-slot schedule as 76 turns at no more than 32 work. Rustfmt parsed the edits but --check reports formatting differences; neither Rust fixture nor Cargo was run. Full WebP output ownership and mounted integration remain separate.

## Paged source at VP8L output boundary

The literal cursor, back-reference cursor, output store and owned output workspace now accept the existing `ByteReadSource` range while retaining their default slice/Vec route. The workspace holds the exact controlled paged donor and returns it on finish or abandon. The owned Huffman description now correctly reborrows the untouched source when advancing. The shared neutral WebP fixture exercises the prelude and table owner into the output admission boundary, checks refusal at 64 Work and verifies the donor and all other operands remain present.

The table array is inline: five `Vp8lHuffman` values together contain roughly 23 KiB of symbol storage. Output admission and finish therefore retain byte-based Work charges, so the 64-Work fixture intentionally cannot advance to pixel production yet. Earlier Huffman-set fixed-work transfers must also be audited for this same inline storage. The next necessary step is funded indirect or paged Huffman table ownership with bounded construction, transfer and retirement; simply treating these copies as scalar metadata is unsound. The existing pixel and cache Vec retirement also remains to be resolved for large exports.

Registered `rustfmt --edition 2021 --check` parsed the touched source and fixture, exiting 1 for formatting differences. Cargo and the fixture were not run because the dependency image is unavailable. The fixture raster expectation was independently checked with system `sips` in the preceding work; this turn did not execute a new decoder comparison.

## Huffman inline custody accounting correction

The current five-table set and each child description embed the 2,328-symbol fixed array. The set birth, child placement, completed table placement, finish and abandon now require and charge their full quoted copy work. The description owned transitions, table placement and meta-table retirement, and direct `Vp8lHuffman::detach` now do the same. Their enclosing per-turn quotes were adjusted to include those charges. This intentionally prevents the 64-Work path from pretending an inline table move is a scalar handoff; the existing fixture asserts that the 64-Work birth is refused without transferring the donor or rosters, then uses a larger grant for the remaining equivalence and retirement assertions.

An indirect implementation must fund construction and retirement of the allocated symbol pages on every success, failure and cancellation path before replacing the inline representation. The existing generic paged collection cannot be substituted without adding those ownership and allocation contracts. No such mount is claimed here. The registered rustfmt parse completed with formatting differences (exit 1). Cargo and the fixture remain unrun because the dependency image is unavailable.

## Paged ordered-symbol owner

`huffman::symbols::PagedSymbolTable` owns one fixed-maximum PagedList, advances one funded reservation or zero-initialization at a time, quotes indexed access, reports copy receipts for reads and writes, and closes through the framework original retirement cursor. Failed allocation carries its retained allocation receipt. The neutral `📋️symbols.json` fixture exercises 2,050 symbols and writes across the 2,047/2,048 boundary, with 64-Work turns after the separately funded full-header admission. Node Buffer independently reproduced the fixture values. The test verifies grant denial and paid terminal closure.

Registered `repo test-rust --no-merge` passed both `huffman::symbols::tests::paged_symbol_storage_retirement` and `job::tests::paged_prelude_huffman_owner_custody_and_fixed_handoffs` (run 20261213T214502643Z-49380-inb04v). The latter required correcting its fixture-specific cache alphabet and bit frontier, and driving donor retirement from its actual demand and work quote.

The symbol owner is registered but not yet used by the decoder. Integrating it requires changing the existing Huffman builder and lookup owners together so that random writes and reads keep paid page-path receipts and every partial or completed tree is closed after success, cancellation, and failure. Its header birth currently needs a grant larger than 64; no 64-Work construction is claimed.

The owner now publishes the existing PagedList reservation and append work/demand before each initialization step, as well as read/write access work and progress receipts. On this fixture the empty-list reservation quote is 108 Work even though the direct funded operation progressed in turns that performed at most 64; a scheduler using the conservative quote cannot admit that reservation on a 64-Work turn. Header admission is separately byte-funded. Both exact Rust tests passed again after adding these demand checks (run 20261213T215226289Z-53385-0gwo09).

## Staged reservation and stable source placement

The symbol owner now uses the existing paid selection-header, frontier and selected-allocation actions, rather than the conservative monolithic 108-Work quote. The selected reservation includes and reports physical header copy bytes. The owner places its PagedList header in `NativeOwnedStorage` under separate allocation and initialization turns; this keeps the frontier binding stable across moves of the outer owner. On close the original header is transferred to controlled retirement before the empty typed backing is paid and released. The native record reservation error path now carries selected physical-copy bytes when a failed allocation retains storage.

The 2,050-symbol fixture asserts every post-admission initialization quote and performed turn is at most 64 Work, covers the first branch at index 2,048, moves the outer owner with a selection pending, and tests denied-work cancellation at ten successive checkpoints, including payload allocation. It passed via `repo test-rust --no-merge` (run 20261213T220121449Z-58900-sk34o8). Four original PagedList selection tests passed (run 20261213T215634751Z-56324-baohb1), as did the original source-transfer integration (run 20261213T215738298Z-56879-gso750). Outer symbol-owner admission remains a separately funded, byte-sized move greater than 64; the paged storage is not yet attached to the Huffman builder.

## Final-slot symbol owner birth

`huffman::symbols::resident::PagedSymbolResident` funds native backing, seeds the seven vacant owner fields directly at their final address through the existing NativeSeedTemplate, then binds the caller alphabet and drives the existing symbol owner. Each prefix contains only vacant fields and can be released without constructing or dropping an incomplete table. Cancellation closes the table before pointer-only boxed handoff and funded empty-box release. The fixture checks the 64-Work admission and each later turn, 24 cancellation cuts including partially seeded metadata, owner movement with a selected frontier, and the same cross-page symbol oracle. Both resident and original storage fixtures passed under real `test-rust` (run 20261213T220402489Z-60193-9wudqm).

The active VP8L Huffman decoder still owns inline arrays. A real splice needs one shared builder that writes through the paged storage, paid paged lookups, and disposal of both partial and completed trees through description and set ownership. No second decoder or hidden inline duplicate was introduced.
