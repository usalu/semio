# Raw BRep preview egress seam

The original picker retains the transport and emits its pending completion ACK in `OriginalMediaAdmission::poll` / `RawPicker::poll`, but `RawPicker::take_format_input` transfers the input to the reserved job before BRep preview generation. The reserved work trait does not provide a reverse page loan. The BRep source immediately hands its GLB allocation into the base64 encoder.

A minimal WIT extension is `record original-media-preview { extent: u32, offset: u32, bytes: list<u8> }` and `preview: option<original-media-preview>` on `original-media-ack`. The preview is legal only on the exact pending complete ACK, with extent in 1..=4 MiB, offset divisible by 4096, and byte length min(4096, extent-offset). The host must stop polling as soon as one page is returned.

The reverse ownership bridge needs implementation before enabling that schema: a paid shared bounded-page slot between the picker and its donated input, similar to `NaturalFileNoticeSlot` and its `ArcLeaseRetirement`. The job must revalidate the original loan and decoder/source ownership, copy one paid GLB page, yield while the slot is occupied, and retain the original GLB until all pages leave. The picker can move the page into its exact pending complete ACK and must close the slot on cancellation, stale loan and terminal settlement. The encoder must start only after paging completes. The ACK and slot retirement must account for page capacity and all constructors and WIT conversions must be updated together.

No ABI or guest code was changed. The repository command ingress remained in host recovery during this investigation, so no build or test was run.

## Store receiver

The Store accepts bounded byte pages only on a pending complete ACK with the full exact owner and loan and an opted-in browser frame. It returns immediately on each page. Reconciliation stops before effects and further polling for a preview turn, and rejects effects and UI patches on that turn. Focused acknowledgement, crossing and dispatcher/reconciliation tests passed; the repository typecheck remained in host recovery. Guest generation and complete-control negotiation remain separate work.

## Guest slot implementation

The opted-in raw picker now shares a single controlled-retirement slot with its donated input. Page storage and each copied range are funded separately; the partial page remains bound to its source address, loan, extent and offset until complete. A second page waits until the picker moves the first into a pending ACK. The reactor selects ready preview owners independently and emits their ACK only after the rest of the turn has produced no effects, UI patches, presence or lifecycle receipts. Rust fixtures cover negotiation, small-grant copying, backpressure and stale loans, and WIT conversion has a preview case.

The targeted `repo cargo check -p semio-plugin-decl-media-ingress --lib` and rustfmt parse check both remain queued in host recovery; these changes have not been compiled or run. The repository reported a Cargo.lock refresh before the check reached the capacity queue.

## Allocation and lifetime audit

The shared slot now uses the framework's fallible shared-allocation admission and exact layout quote, including the actual allocation marker and its two-unit work demand. Preview Vec reservation records the physical capacity marker, retains the allocated page on allocator overcapacity, and reports the retained progress with the refusal. Publication refuses yielded input, incrementally copies under both byte and fuel grants, and rejects a different source address during a partial copy. Input close now includes the controlled preview lease in its demand and closure before reporting completion; the picker closes the other lease.

The WIT preview conversion fixture now checks all loan, owner and sequence fields. The Store crossing has a new activation-change-during-preview case; its Bun suite passed 9 tests. The Rust fixtures add one-unit copy, source alias, partial cancellation retirement and injected allocator overcapacity cases, but have not run because native execution remains capacity-blocked. The guest binds raw access to the live instance key via `with_slot`/`admit_command_origin`; activation is not a WIT preview field, so the browser's child/binding generation check remains essential.

Slot access uses nonblocking lock attempts: a busy slot defers publication or delivery, and the fixture covers that backpressure. The source-level audit checked the exact shared-layout helper and allocation marker protocol against the framework's retained vector and Arc implementations. The WIT carries the original loan and transport identity; live activation remains bound by the native lifetime key and the browser child generation rather than by a new WIT field. `repo limits` passed the three changed guest source/fixture files. Native Rust fixtures and WIT conversion remain unrun.
