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

## Shared canonical builder and paged symbols

The inline Huffman builder now shares its canonical counting, validation, placement frontier and prefix-slot calculation with `huffman::paged::PagedCanonicalBuilder`. The paged builder borrows the exact initialized resident and original code-length roster, funds each page write and lookup, and returns control before the resident is retired; it does not construct an inline mirror. In the actual paged WebP owner fixture, the builder consumes the green roster parsed from that fixture, reaches completed placement in 64-Work turns, preserves the frontier on cancellation or denied work, compares paged prefix results to the inline result, then pays resident retirement. The fixture WebP raster had previously been independently checked using system `sips`.

The existing inline canonical and actual WebP owner fixtures passed in run 20261213T221536205Z-69406-23a97e. Invalid-tree, paid-detach and bounded-initialization tests passed in run 20261213T221607731Z-69632-d6wy70. An independent neutral three-symbol canonical-code fixture passed in run 20261213T221657893Z-70574-9o2bxa. The actual entropy and durable decode owner still use inline Huffman tables; the new shared paged builder is exercised by these fixtures but is not mounted into that decoder.

## Paid paged lookup in the existing literal cursor

`Vp8lLiteralCursor` now uses a shared `PrefixTable` interface with its existing inline Huffman table as the default. The paged canonical builder supplies an original page-read demand and receipt. The cursor derives the candidate bit and prefix first, checks the combined item, copy, depth and Work grants, then commits the source frontier only after the funded lookup succeeds. This retains the existing exact input borrow and inline path.

The actual WebP fixture builds five paged tables from the decoded rosters, drives the shared literal cursor over the original controlled donor and compares the first RGBA pixel and cursor frontier with the inline cursor and the previously checked `sips` oracle. A separate neutral two-symbol fixture verifies that a denied lookup leaves the input frontier unchanged, then pays the paged lookup and yields its expected pixel; donor identity and funded retirement are checked. Those two tests and the existing inline ImageIO pixel/refusal test passed together in run 20261213T222419290Z-74597-zoyum0.

The production retained output owner still holds inline tables. Mounting the paged route requires moving canonical control into an owned snapshot with per-turn reborrowing of the original roster and resident tables, then integrating the backreference/output and retirement paths. The current paged builder is a borrow-based primitive and is not a self-referential retained owner.

## Durable paged canonical owner and output cursor

`OwnedPagedCanonical` takes each original roster Vec, retains its pointer, places canonical control and the paged symbol resident in separate paid stable native backings, and lends both to shared canonical build and lookup turns. Cleanup first retires the symbol resident, releases stable child backings and retires the exact roster. Twenty-four partial-construction cancellation cuts passed with zero-Work denial and terminal cleanup (run 20261213T222920310Z-78673-8xruo3).

The existing literal, backreference and output cursors now accept the same PrefixTable contract, defaulting to the previous inline table. They preflight the original lookup item, copy, depth and Work quote before advancing a source bit. The real paged WebP owner fixture transfers all five parsed roster Vecs to durable paged canonical owners, drives the existing output cursor over the exact controlled source, compares all four RGBA pixels with the previously system-sips-checked oracle, and retires all owners. That focused test passed in run 20261213T223307418Z-81397-xs2bln.

A separate two-symbol distance-table variant checks that denied paged backreference lookup preserves its bit frontier, then produces the independent ImageIO overlap pixels; it and two existing inline backreference/output regressions passed in run 20261213T223551011Z-83382-1i05ts. The variant changes the distance roster to force the paid non-singleton lookup, so it is a cursor guard test rather than a claim about the original encoded tree.

This remains below the production retained decode job: the currently mounted `OwnedHuffmanSet` and `OwnedOutputWorkspace` still store inline tables. Replacing them requires a paid pointer-sized table owner handoff and staged retirement rather than moving five large control headers or building a duplicate table set.

## Pointer-sized canonical handle and normal roster preparation

`PagedCanonicalSlot` now takes the exact roster before staging a vacant canonical owner in final native storage. It binds that roster, builds in place and publishes the completed original as a pointer-sized `PagedCanonicalHandle`; slot and handle both have funded cancellation and retirement paths. The actual WebP output fixture was updated to build five of these handles, move the outer slots and check original roster pointers, then drive the existing full output cursor. A separate fixture covers 32 cancellation cuts through slot construction.

The shared `NormalRosterCursor` now accepts the same paid PrefixTable contract, defaulting to its existing inline meta-tree. Candidate bits are not committed until the paged lookup grant succeeds. A normal-roster fixture builds a paged meta-table from the ImageIO prelude and checks the original controlled source, token frontier, decoded lengths and cleanup. This prepares the upstream description parser to consume a paged meta table; it is not yet a production table-set mount. `DescriptionState` still embeds an inline meta tree and final tree, so changing only the set/workspace fields would leave the >64-Work upstream block.

Rustfmt parsed the new handle, roster and fixture sources, exiting 1 for formatting differences. The exact native Rust selectors are queued for the next available Cargo lane; no Cargo build was started during the concurrent Layout run. These edits are not yet type-checked or runtime verified.

## Shared description control and exact handle retirement quotes

The same description parser control now drives both the original inline meta-table route and the paid PrefixTable route. The real ImageIO normal-description fixture starts at its original discriminator, supplies a paid paged meta-table at the backend boundary, resumes the same parser to expand the real roster, and verifies donor identity and retirement. It and the full WebP output fixture passed in run 20261213T225400253Z-96301-1yk7ih. The meta handle is supplied by the fixture: production `DescriptionState` still owns inline meta and output trees.

`PagedCanonicalSlot` also has a per-field vacant native template and a separate exact-roster bind, so an enclosing owner can create it at its final address without moving its control header. Its vacant-seed/bind/handle/cleanup fixture passed alongside the actual output and paged normal-meta fixtures in run 20261213T225203196Z-95057-2dkojm. The slot handle is exactly one pointer wide. Exact copy, capacity, release and depth retirement quotes now propagate through the resident, canonical owner, slot and handle; 32 construction-cancellation cuts driven with those exact grants passed in run 20261213T225559277Z-97566-6vuhqq.

The remaining genuine mount is the paged description backend which must privately retain the exact original source, stage and retire the normal meta roster/handle, move the completed final roster into a handle, and return source plus handle under paid custody. The source is not safely replaceable by an unbound same-length borrow. `OwnedHuffmanSet` and `OwnedOutputWorkspace` remain inline until that lifecycle is connected.

## Enclosing source custody during table parsing

The existing production `OwnedHuffmanSet` now keeps the exact source owner and all roster buffers in the set throughout each description. Its child is the existing description state alone; each turn temporarily borrows the private same source and roster. Completion takes the built table, and cancellation discards only the fully paid inline child state. This removes repeated source-controller and roster handoffs while retaining the existing inline route. The real source/roster composition, paged donor/output, Sharp publication and one-item cancellation/retirement fixtures passed in run 20261213T225914602Z-99596-871hax.

This source-owner step does not mount paged description tables: `DescriptionState` still has inline meta and final arrays. The next backend can reuse the same privately held source and `DescriptionControl::advance_parse`, the paid paged meta-table and the final pointer-sized handle without trusting a caller-supplied same-length source.


### Shared canonical owner checkpoint

The paged canonical table now factors its funded core and symbol lifecycle into `CanonicalOwner`, borrowing the retained lengths during a turn. `OwnedPagedCanonical` keeps the exact roster and delegates to that lifecycle; the final-slot seed initializes the nested fields in place. This enables a later description meta owner to lend its own nineteen lengths without another parser or roster allocation. The production description and owned output are still inline; this checkpoint does not mount paged WebP decoding.

The grouped native run `20261213T230546775Z-6040-y8a2v0` passed four tests: vacant seed/bind, cancellation custody, the shared paged meta parser, and the original source through shared output. A preceding compile caught a stale `closing` field projection, fixed before this run. The broker automatically reclaimed an idle lane when the host fell below its 8 GiB gate; no manual cleanup was performed.


### Retained set mounting seam

The active `OwnedWebpDecoder` selects `OwnedHuffmanSet<Vec<u8>>` and inline output. The paged prelude currently reaches that set only in tests; the set embeds five large inline tables and an inline description, so a backend enum inside that allocation would remain unschedulable at 64 Work. A funded paged route needs staged native placement for its set and description, a canonical meta owner borrowing the description’s nineteen retained lengths, exact roster transfer into each paged canonical slot, and paid retirement of partial seeds and handles before source release. The resulting handles must then enter the shared generic entropy/output cursor via a paid retained workspace. The previously passing shared-parser fixture supplies its meta roster manually and does not prove this mount.
