# Canonical weather writer integration boundary

The active Energy file exporter accepts only a snapshot, whose weather authority is a link. The actual resolved EPW snapshot exists in the asynchronous simulation weather reader; it is not present at the synchronous export boundary. Canonical capture therefore must be performed while resolving the authored station and exact pin, then committed atomically with that identity to the owner. Merely invoking a new sink during simulation or export would either discard the captured bytes or resolve a potentially different head.

`natural::write_epw` streams lexical fields into `fmt::Write`, but is one synchronous call without a continuation or cancellation point. A sink cannot return `fmt::Error` for a denied page grant and later resume without restarting the writer. A bounded capture needs a resumable cursor over header, record, field, delimiter and byte offset; each admitted turn advances into `PagedUtf8` or `PagedBytes` using funded reservation and placement, and closure retires any partially captured pages. Ensure the canonical UTF-8 byte limit is checked cumulatively and splits preserve UTF-8 where the chosen text owner requires it. Persist and decode that exact canonical source under the same retained mutation as link/pin, with native Pack, JSON, SQLite and inverse following the existing owner handoff.

No production source was changed or tested in this investigation. The independent natural-codec lexical fixture and isolated owner red law remain separate evidence; neither proves cross-profile transfer.

## Resumable writer increment

`EpwWriter` now emits at most one UTF-8 token fragment per call under a caller-supplied byte budget, and the synchronous natural writer consumes that cursor. It borrows the snapshot, holds only its position and two formatted integer fields, and retains no partial EPW file. A sink must leave its input unmodified when returning an error. A caller supplies at least four bytes when advancing non-ASCII input; zero output can also mean an empty token. The fixture law exercises 4-, 5-, and 17-byte grants, Unicode and refusal before retry. The previous independent D3 check validated the same neutral lexical fixture.

The Rust change and its regression are not compiled or run under current host admission. This cursor is a producer seam only: page admission, ownership, cancellation/retirement of captured pages, station/pin association, persistence, and browser portability remain unimplemented.

## Retained text and Pack seam

`PagedUtf8<N>` implements `ArtifactCanonicalJsonTree`, `NativeReceive`, and owned DSL text receiving. Its `retained_chunks()` exposes the original paged strings. Energy’s current Pack projection receives an erased `ArtifactCanonicalJsonText::Native` trait object and its `text()` helper accepts at most one chunk. The controlled Pack cursor can encode `IntrinsicTextSource(TextReadView)` and `TextReadView::from_chunks` borrows a concrete paged chunk list, but the erased `Utf8Text` view does not expose that list. Implement a general borrowed chunk adapter, or map the weather source directly before erasure; do not flatten the complete source just to satisfy Pack. The separate synchronous borrowed encoder still rejects text-source views.

The active Energy file-transfer and editor paths are owned by the SVG worker. No Energy aggregate, schema or file-transfer changes were made in this investigation.

## Typed paged Pack projection

`FieldProjectionView::intrinsic_paged_text` now lends a `PagedUtf8` owner directly through `TextReadView::from_chunks`, preserving the original UTF-8 pages for controlled intrinsic Pack emission. A neutral JSON fixture covers multichunk Unicode, NUL, and empty input; the focused Rust law reads through bounded 17-byte windows. D3 CSV and the platform UTF-8 codec independently checked the fixture in repo run `20261228T020024913Z-22634-v937h4`. This fixture check does not exercise Rust or Energy Pack. The remote Rust test call was cancelled after approximately 90 seconds without a result; no Rust verdict is available. The adapter is not yet mounted into Energy’s snapshot, selection, persistence or export.

## Chooser and run ownership boundary

The active chooser commits `bind-weather-file` and launches `ReadStation`; the task resolves the link to EPW Pack and returns `StoreWeatherStation`, which writes only transient UI state. There is no source-carrying retained mutation or transfer receiver for an owned capture. The actual simulation reader removes its `records` list from the EPW header, binds one `EpwRecord` at a time in phases 12–13, then retires that row. Capturing canonical rows there is feasible without a second full decoded snapshot, but simulation owns this temporary read and has no path to commit the result to the model. A correct selection-side producer must either move that paid receiver into the chooser’s retained task and add an atomic source-and-link commit receiver, or establish an equivalent retained source transfer from it. Neither retaining and discarding a duplicate during simulation nor passing a whole EPW through the existing string command satisfies portability or paid ownership. No Energy implementation was changed in this investigation.

## Task publication ownership

`TaskResolution::Emit` exposes `artifact_mutation_pages`, but the live reactor task lane serializes all mutations through `encode_mutation_lane` into a single `Vec<u8>` before scheduling the resume. This is not an exclusive paged-owner transfer. The existing retained tool-operation publication machinery under `🔌️plugin/🧵️retained-command/🔄️full-operation` is the candidate for a chooser-side reserved job, with a matching typed Energy atomic source-and-link mutation and receiver. Task cancellation, stale link/pin checks and inverse ownership must use that lane’s existing admitted lifecycle. This investigation did not change production code or run a native test.
