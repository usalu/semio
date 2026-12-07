# Layout clipboard producer progress

The schema and synchronous domain prototype cover page-scoped frame copy, dependent stories, image links and styles, identity remapping and paste placement. The synchronous hooks and generic adapter are interim only: their whole-document scans, cloning, JSON conversion and destruction do not meet the retained-work contract. They must not be presented as a completed bounded producer.

## Retained producer design

Capture the original request input and seal the exact snapshot read before any work. Resolve the page from the invoking window configuration. Walk selection, frame and content references incrementally, enforcing byte, identity and count limits during admission. Incrementally clone each selected native row, then serialize using a domain JSON source with a paid cursor. Cut must stage the clipboard write and lock-aware frame removals into one completion. Paste must use an incremental JSON grammar cursor and domain hydration, scan existing identities incrementally, stage remapped content and frame mutations, and preserve the invoking window placement. Cancellation must publish nothing and retire every retained object in paid bounded close turns.

Drawing's implementation provides the framework lifecycle reference but its model cursors, cloning authority, encoder, hydration and retirement are specific to Drawing. Layout rows already derive RetainedClone, NativeReceive, RetireOwned and CanonicalJsonTree. The generic ArtifactCanonicalJsonTreeCursor and OriginalJsonReceiving adapters can potentially reuse these traits, pending verification for the complete packet and ownership lifecycle. Layout also has reusable retained snapshot-read sealing in its page drawing/export jobs. Incremental dependency traversal, staging, publication and retirement still need implementation and tests; wrapping the synchronous functions in artificial phases is insufficient.

The independent JSON schema/oracle remote run was refused because execution preparation was full. The native test request timed out after 300 seconds without a result. No local duplicate has been launched. A later source-only test covers page-2 placement with an unlocked layer and rejects selecting page-1 frames from page-2.

Pinned nightly rustfmt parsed the clipboard module and focused test after the packet retained derives were added. This checks syntax only, not type correctness or behavior. The generic framework provides `ArtifactCanonicalJsonTreeWireCursor` for typed owned output and `OriginalJsonReceiving` for retained native JSON input; compatibility with this packet and exact Clipboard wire semantics still needs verification.

The original interim Cut hooks disagreed on locked frames. The new Cut-specific fragment hook and removal hook now resolve the same editable subset from the same request snapshot; a retained Cut producer must preserve this policy and stage both outputs atomically.

The shared clipboard schema now references the existing Layout snapshot definitions for each row type; its AJV oracle registers the local snapshot schema and checks a real rectangle and invalid empty frame. The Rust placement test now consumes the same geometry fixture as the gl-matrix oracle. These additions are not yet executed.

The stock demo page-2 contains no layers. Paste now stages the same default `layer-1`/`Layer` layer used by Layout frame-creation conventions when the page is empty, while retaining refusal when existing layers are all locked. A new Rust law applies the generated layer and frame mutations to the stock page-2 snapshot.

## Required producer tests

- Copy an image and a text selection with long content under a one-item, small-byte grant; require multiple paid turns, exact link and style references, and a fragment equal to the independent schema witness.
- Cancel during source sealing, dependency scan, row clone, encode, parse, hydration, identity scan and output staging; require no clipboard write or mutations, followed by bounded complete retirement with no leaked owned state.
- Cut an unlocked and a locked frame together; require one defined selection policy and verify that the fragment contains exactly the frames removed, with one undo restoring all removed frames.
- Paste from two windows targeting distinct pages and placement anchors; require only the originating window page to change and reject foreign or missing origin authority.
- Verify exact byte caps before allocating oversized source content, oversized input and high-cardinality tables, and test low grants against no-progress admissions.

## Current implementation milestone

The editor trait exposes a Cut-specific fragment hook; the shared clipboard producer calls it for Cut, and Layout uses the same editable frame subset for fragment and deletion. Empty pages now stage `CreateLayer` with `layer-1` and `Layer` before inserting frames. Rust and shared neutral fixture cases cover both policies. A resumable selection matcher advances one frame membership lookup per step against a sorted bounded selection slice; its funded adapter yields on cancellation or exhausted budget and consumes one fuel per row. The production hooks still drive the scanner synchronously and the lock lookup, cloning, codecs, mutation preparation and cleanup still require retained turns.

Pinned nightly rustfmt parsed the initial Cut and layer changes. The later funded scan code and the added behavioral tests have not been compiled or run.

The standalone `PacketEncoder` now drives the native canonical wire cursor using original-effect grants, checks the measured byte cap before wire allocation, and supports paid close. The shared `OriginalJsonReceiving` now declares an explicit `Canonical` or `WellFormed` input policy; the latter preserves grammar and NativeReceive while accepting whitespace and noncanonical field order. Store and Drawing operation-wire callers explicitly retain canonical mode. The redundant standalone grammar adapter was removed in favor of that shared pipeline. Retained input custody, selection/dependency owners, atomic staging and live-job integration remain outstanding. The new codec tests and latest scanner changes have passed syntax parsing only; the fleet currently reports zero idle workers.

A retained `ClipboardSource` now captures the original reserved input and duplicates/seals its exact snapshot read under original grants, but no live job yet drives it. Clipboard hooks now require the exact typed Blueprint or Preview window owner and its extant active page; missing/foreign owners, stale pages and overlong page identities are refused.

Selection preparation now has an allocation-free fixed index table ordered by the dependency-free `semio-framework-value-sort` `HeapSortCursor`, one admitted compare/swap per turn; frame lookup uses those indices without copying original selection strings. Page lookup, layer lock lookup, selection matching and ordering all expose funded step adapters, though the synchronous editor hooks still drive only their synchronous variants. The Layout model lock predicate now reuses the same resumable local/parent layer scan. The latest model and selection-order edits are awaiting a syntax/type check; the formatter was canceled while machine memory was reserved by ongoing builds.

`ClipboardPreparation` now composes exact input/snapshot custody with `SelectionPlan`, which performs paid page lookup, indexed selection ordering, unique-ID counting, frame scanning and shared parent-layer lock scans. A one-fuel-per-turn Cut plan test checks the shared fixture. The preparation is not yet a reserved job: row clone authority, dependency closure, native receiver, mutation/effect staging, cancellation close and dispatch remain required.

The preparation helper currently reports typed value refusals rather than a published Clipboard fault; the live job must translate empty selection, missing/foreign origin, incompatible media, malformed data and capacity limits into their correct completion faults. It must not publish early or treat these refusals as successful empty completions.
