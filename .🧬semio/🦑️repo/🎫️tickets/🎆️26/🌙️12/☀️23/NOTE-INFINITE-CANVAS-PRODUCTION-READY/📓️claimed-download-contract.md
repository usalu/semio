# Claimed download: retained Note migration boundary

This is a read-only contract review. No production source or schema was changed, and the proposed migration has not been compiled or exercised in a browser.

## Existing authorities and limits

- Guest `ArtifactOutputChunks` is an operation-owned paged queue with a 4,096-byte maximum page and a 134,217,728-byte global total ceiling. Its admitted per-operation maximum is fixed when the queue is born. The typed command staging path constructs it from `contract.max_output_bytes`; Note `saveDownload` currently declares 262,144 bytes, so it cannot produce an arbitrarily large PNG or PDF merely by changing a browser validator.
- Note natural JSON has a 16,777,216-byte format limit and currently uses the separate natural structured media export path. The current PNG/PDF retained command encodes 3,072 raw bytes into each up-to-4,096-byte base64 queue page and marks the download `base64`; it also holds rendered output as a Vec before paging. The declared 262,144-byte command output ceiling is therefore a base64-byte budget on this current path, not a 262,144-byte raw image budget. PNG drawing is capped to 4,096 pixels on the longer edge; PDF geometry has its own page edge bound, not an established file-size guarantee.
- `OriginalDownloadCustody` binds operation/generation and its original Source, keeps one offered page and exact acknowledgement, and retires the held queue and source through paid close/cancel. Its page offer requires 1–4,096 bytes and pays a copy/capacity receipt. A page is acknowledged with the exact offset and length before advancing; EOF, close and cancel retain their existing original authority.
- WIT `mounted-download-control-event` already carries instance u32, activation generation u64, operation/generation/offset as decimal strings and length u32. The lift and raw-media reactor enforce canonical u64 decimals, read/close/cancel length zero and acknowledgement length 1–4,096. The WIT acknowledgement carries the same identity and optional bounded byte page. None of these needs a larger page or wider offset to represent a 128 MiB source.
- The claimed metadata JSON schema `plugin/🧬️schema/📤️claimed-download/🔣️.json`, actor parser `actor/🖼️wire-turn/📥️claimed-download/🟦️.ts`, browser actor offer parser and schema, and renderer `ClaimedDownload` all independently cap the announced total at 65,536. The renderer marker regex also permits only five decimal digits. Its page cap is independently 4,096 and must remain so. Actor metadata payload has its own 65,536-byte cap, and filename plus MIME have a separate combined 65,536-byte bound: these are metadata limits, not file totals.
- The browser reads one raw page, awaits the sink write, acknowledges it, then advances the u64 offset; it closes the paid source before exposing the file, and cancels/aborts on failure. The streaming file picker sink has bounded in-flight pages. The portable buffered sink retains 1 MiB Blob blocks up to the accepted total, plus its 1 MiB working block: it is bounded by the chosen contract but is not constant-memory streaming.

## Gaps before a Note claim is safe

1. A schema-owned total ceiling shared by Rust, actor metadata, action-offer validation/schema and renderer marker/drain should replace the geometry-specific 65,536 literal. The existing queue ceiling is 128 MiB; per-operation declared limits must remain at or below it, and the actual sealed byte count or exact admitted cap must be defined consistently in every marker and validated before the sink opens. A 128 MiB ceiling needs up to nine decimal digits, not five. A cap increase must not increase the 4 KiB page/ack limit, metadata size limit, per-turn grants or pending-turn limit.
2. The Note producer must explicitly request a truthful per-format output budget and enforce it before publication. PNG/PDF claimed output must produce identity/raw bytes in paid pages; feeding its present base64 pages to the raw claimed sink would produce a corrupt file. The current painter retains a whole rendered Vec, so replacing only the final page encoder does not establish a bounded renderer allocation or responsive cancellation. Those ownership and refusal paths need their own proof. Natural JSON is currently a different segmented media producer and should not be relabelled as a claimed command without an actual owned route.
3. `with_claimed_metadata` exposes the queue maximum; `with_claimed_metadata_context` exposes the sealed byte count and source encoding. Neither exposes notice. `PublicationPageIntent::Download` accepts a claimed tuple but explicitly sets notice to None. Repository call-site search found only `advance_pending_result_page(cx,None)`; the claimed metadata methods have no callers outside their definitions. The live mounted result path therefore still needs an original-Source-borrowed metadata handoff and owner-bound routing before one can assert that the claimed branch is reachable.
4. Actor `parseClaimedDownloadMetadata` accepts exactly four values, with the third exactly `semio-claimed-handle-v1`; the general download publication serializes the producer encoding and optionally a fifth `{notify:…}` item. A claimed publisher must use the claimed marker for identity/raw-byte custody and preserve a bounded notice through the declared effect schema/parser and delivery flow (or an already-declared separate notification), rather than silently dropping it. Existing notices are bounded to 2,048 bytes and 512 characters. Keep filename, MIME, encoding/marker, byte count and notice tied to the same Source and operation/generation throughout delayed publication and retirement.
5. Tests should use one shared language-neutral fixture for 65,536, 65,537, 16 MiB, the chosen maximum and maximum+1; invalid decimal/foreign generation; no bytes beyond cap; 4,096 versus 4,097 page; denial/retry at offer and acknowledgement; cancel before and after a sink write; notice and metadata preservation; raw PNG/PDF bytes compared with independent decoders; and exact owner close with no half-published output. This must include actor/WIT, guest custody and browser delivery against the same schema, not just a widened parser unit test.

The browser lifecycle owner was notified of the cap, raw-encoding, notice and live-source gaps. There is no evidence that simply replacing the constant is sufficient, and no new guest/build run was started.

## Note producer ownership prerequisite

The existing Note work owns `Phase::Render` and `Phase::Write` outside its controlled retirement envelope; `begin_close` replaces that phase and drops its scene, painter and rendered Vec immediately. Its final page preparation allocates an input copy and base64 output while quoting only output capacity. It is not an exact paid Source owner as written.

The issue reaches lower owners. `PdfExport::new` surveys the whole drawing and builds font subsets synchronously, and its final step lowers and serializes the whole document. PNG prepares whole scene layers, allocates a raster band and uses `PngStream`/`ZlibStream`; `PngStream::finish` assembles a complete Vec. Those objects have no demonstrated original paid allocation and retirement interface. A claimed marker does not fix those costs or cancellation ownership.

A neutral Note fixture now records positive and refusal boundaries at 0, 1, 4,095, 4,096, 4,097, 65,536, 65,537, 16 MiB, 128 MiB and max+1. AJV 2020 and the independent arithmetic oracle passed all ten in run 20261227T022517171Z-22537-6el12b. It is an acceptance fixture only, not a producer test or proof of a working Note migration.

The host agent is implementing the original-Source claimed handoff; the export agent owns browser metadata and notice transport. Note producer encoding, output budget and route are deliberately not switched until paid renderer/scene owners and the entire handoff can be used together. No Note production or manifest files were modified in this prerequisite tranche.


### Funded paged PNG prerequisite (2026-12-27)

The framework pixels crate exports and links `PagedPngEncodeWork`. It writes a valid stored-DEFLATE PNG into retained pages with bounded original-source effects, explicit output handoff, cancellation, and paid owner retirement. It currently requires a complete immutable RGBA owner and enforces a 64 MiB encoded-output limit; it does not yet accept Note’s incremental painted bands, and Note still uses its existing `PngStream`/`ZlibStream` route. Thus this work does not establish a safe Note claimed-download producer.

The paid owner now admits contiguous `RasterLease` source spans. A turn bounds the span by body, input row, DEFLATE block, output leaf, item/copy/depth grants and remaining work; it pays source access and checksum work before borrowing and writes through the existing paid reserved-byte-span operation. Paged raster sources retain their original per-byte path. The previously unlinked `paged_batch` tests are now linked and consume the shared PNG JSON fixture; they check an independent Rust PNG decoder, one-item grants, cancellation and retirement. Rust compilation and those tests have not run.

Light verification: PNGJS independently encoded and decoded both shared fixture pixel arrays, and `repo limits` passed for the pixels Rust compile unit. This establishes fixture sanity only, not Rust output parity. No Cargo build was started.


## Original Source lifetime and remount boundary

The retained actor context does preserve one admitted Source while the same operation and generation advance through increasing epochs. Its `OriginalActorContextSlot::dispatch_step` validates the next input and borrows the admitted context; custody additionally verifies the payload authority, clock and deadline. This establishes same-context continuity, not that a finished command is still routed to that context.

The reactor `raw-media/📸️projection.rs::ProjectionSource` is a concrete ownership pattern: admit a paid `OriginalCallerSourceLoan`, validate the bound Source on each frame, keep the loan while capture is live, close the guest first, then return the loan in paid retirement. `🎞️command/📥️custody/🎟️source/🦀️.rs::OriginalCommandOrigin` has the same ordering and tests rejection of foreign retirement. Repository references show the projection type is reexported but do not establish an active caller. It is not evidence that download control can re-enter a completed actor.

The claimed download remains deliberately unmounted. `MediaTransfers::receive_claimed_checkout` has no production caller, and raw-media download control invokes `mounted_download_step` with the current context without acquiring or remounting an owner. A safe mount requires an actor-owned original Source continuation that survives publication, terminal result acknowledgement and view detach; it must retain the exact operation, generation, payload authority, clock and deadline; feed ordered read/ack/EOF or cancellation turns into `mounted_download_step`; retry paid closure on insufficient grant; and return the Source loan only after custody and all descendants are retired. Any foreign Source, changed identity, or post-close read must be refused. A detached browser receipt by itself does not confer that guest authority.

The existing original-download custody paid test drives multiple turns on one original caller through read, acknowledgement, EOF, close and retirement; the added fixture asserts the five-field metadata and foreign-caller rejection. It does not exercise actor/reactor remount or view detach. The new wire and pending-page tests remain authored but uncompiled; no native run has been claimed. The missing integration proof must drive the real retained actor and raw-media control through success, denied-grant retry, cancel, foreign Source, terminal acknowledgement, detach and complete paid retirement before mounting the claimed publication.


## Rust retirement receipt wire

The backbone response now has a distinct `browser-actor-retirement` variant. Before decoding that kind, the Rust wire validates exact outer and nested fields, nonempty bounded Unicode owner strings, canonical nonzero decimal u64 generations, bounded instance ID and the two declared outcomes. Event and Ready keep their existing wire settings. The added Rust test reads the shared retirement fixture and exercises owner round-trip and invalid cases.

The independent shared TypeScript test passed 2/2 (17 assertions), and the sync manifest limits report no violations. The Rust test and actual Rust codec have not been compiled or run. An attempted standalone `rustc` command was routed to managed Cargo capacity and cancelled while waiting, before admission. This change only parses and encodes the receipt; it does not produce a native signed retirement witness or establish guest cleanup.


### Paid PNG band source

The linked framework encoder now also exposes `BandPngRasterSource`: it holds at most one original Vec band of 1–32 complete rows, admits bands in image order after an explicitly paid ownership transfer, pauses when the next byte is absent, and returns a consumed allocation under another paid transfer for the caller to retire. Cancel retains the current band within the encoder’s ordinary paid close. Contiguous band bytes use the existing funded span emitter. The API does not allocate or retain a complete raster and it does not switch Note to the new route.

`🧵️band.schema.json` and `🧵️band.json` provide six language-neutral acceptance cases. The ticket’s `🧪️png-band-oracle.cjs` passed AJV checks for those cases and independently round-tripped both existing pixel fixtures with PNGJS. Linked Rust tests cover band sequencing, decoder parity, denial and cancellation; these tests and the Rust implementation have not been compiled or run. The PNGJS check validates fixtures only, not bytes from the Rust encoder. The actual codec unit is near its physical source limit according to `repo limits`; the report of 238,333 bytes may not account for the entire newly nested module and must be reconfirmed during native admission.

The caller still needs to provide a correctly funded raster-band producer, explicitly retire each returned band and published PNG owner, and handle backpressure and claimed-download custody. Existing 64 MiB PNG output limit and Note route remain unchanged.


## Local segmented retirement request

The WIT retirement entry forwards through the reactor to `PluginApp`; the previous generic default refused it. `VcsArtifactApp` now forwards to `MediaTransfers`, which marks the exact resident operation in a fixed 64-bit request mask. An accepted request is idempotent while pending and prevents subsequent reads. Existing live maintenance stage 2 quotes and pays the transfer to `MediaDownloadRetirement`, then runs its bounded close. Normal instance-close and media-cancel transfers clear the request mark. The WIT result acknowledges admission only; it is not a terminal-retirement receipt.

The existing builder contract test now asserts request admission separately from paid completion, denial of an unknown ID, post-request read refusal and preservation of another live output. It reads a neutral fixture, which SQLite independently parsed. `repo limits` reported zero violations for instance docs and maintenance ladders (the latter at 247,777/262,144 bytes). Neither Rust test nor production code was compiled; actual local-host invocation and scheduling remain to be verified.

A separate claimed completion/checkout fixture was authored against same-Source paid download construction and EOF close. It remains uncompiled, and does not prove a retained actor remount or browser host capability. A retry of an already checked-out owner now validates its exact Source before reporting success. Claimed publication remains unmounted.


## Mounted download control Source guard

The active `NativeLifetimeSlot::command_origin` already retains the real command Source loan through instance closing and descendant retirement. The reactor mounted-download control now requires this loan to be admitted and nonterminal, validates its original Source binding and clock, and only then enters the instance; existing activation, operation, generation, offset and custody checks still apply. The shared origin fixture specifies refusal before admission, success for the same Source, refusal of a foreign Source and refusal after return. SQLite independently checked those expected values.

This guard does not rebind a different Source, prove a post-terminal reactor control turn, mount the claimed result page or make a local browser host capable of consuming it. The raw-media package limits passed. The pre-existing reactor-lifecycle compile unit is over both limits (4,740/4,000 active lines and 277,260/262,144 bytes); the Rust tests and full reactor graph remain uncompiled. A producer, explicit host capability, paid result publication, retained actor control integration and cancellation/close receipt still require end-to-end proof.


### Note band producer prerequisites

The current linked Note PNG export remains the synchronous whole-image path. Its scene conversion now lives in shared `prepare_png_drawing`, which the existing writer itself calls; the exact style, glyph, image, white-background and loss handling remain the same. A source-linked test prepares the all-native-kinds Note scene, paints 32-row bands and compares them with pixels independently decoded from the current Note PNG.

The drawing PNG crate now exposes its formerly unlinked band renderer. Its canvas tracks the global top row; edge coverage retains global coordinates while indexing local band storage, and image sampling also uses global row coordinates. Full-image canvas origin remains zero. Tests compare vector scene output at 1, 17 and 32 rows per band, plus a PNGJS-authored image crossing band boundaries, against the existing full renderer. An existing resvg test supplies a separate raster oracle. The source-linked CSV fixture passes AJV validation, and PNGJS checks its band assembly independently. Neither the Rust comparison nor the Note test has been compiled or run. The drawing PNG and Note render compile-unit limits pass.

The existing renderer is still not an original paid producer: preparation recursively clones and decodes images, and each drawing band allocates and traverses the complete scene synchronously. A safe end-to-end migration still needs a resumable, funded scene/geometry/image raster cursor and explicit ownership and retirement of its band, intermediate canvas and decode state before the paid encoder can consume it. The Note route has not been switched.


## Claimed instance teardown

The instance close selector now places claimed checkout into the existing segmented-closure rung. Its quote follows the current custody phase; a paid close first marks closing, returns the claim to its original receiving scope, repeatedly retires the reserved output, closes the original Source and finally removes the paid header. The close terminal and its diagnostic require the complete checkout header to be absent. Foreign Source retirement remains a refusal.

The expanded neutral fixture specifies a blocked close before retirement, foreign Source refusal and an unblocked checkout afterward; SQLite independently validated those values. The authored Rust custody fixture exercises completion, checkout, page control and direct checkout close, but has not been run and does not yet execute the instance close ladder. `repo limits` passed the docs, instance close and ladder manifests; the ladder is near its byte cap at 247,829/262,144. The separately identified reactor-lifecycle cap breach persists. No Cargo build was started.

## Host support before publication

The shell has separate signed and local transport paths. The local turn pump now consumes an exact receipt forwarded by the generated component bridge. The host can begin the download only when the exact browser path has an independent cancel coordinator and the guest can retire that checkout from the instance-close ladder.

An initial broker capability currently cannot select this route by itself. Both the local instance-open producer and signed Store activation send an empty grant list. The generic WIT bridge discards initial grants, and event dispatch does not use them to provision the mounted publication context. A real grant would need broker-backed issuance, exact instance lifetime binding, and independently tested reservation and retirement. A UI option, view identity, global flag or manifest entry would leave that authority ambiguous.

In the paid mounted typed-operation publisher, an advertised consumer must reserve the exact claimed page intent before ordinary completion is taken. It accepts guest checkout custody there under the admitted original Source. The same checkout supplies metadata through the pending-result-page transition and remains owned through the terminal browser acknowledgement and source close. Producers without that support retain the ordinary export route.


### Funded band canvas

The drawing PNG crate now exposes `PaidBandCanvas`, an original owner of the same Canvas used by the existing renderer. It validates the 4096-column, 32-row band limit, admits the empty canvas under an original effect, reserves its two backing vectors against a quoted retained-capacity grant and records actual capacity, then initializes at most 256 elements per funded turn. Cancel closes even partially allocated or initialized state through `ControlledRetirement`. It does not expose a painting operation or change the Note export route.

A source-linked CSV/schema fixture covers seven dimension cases; linked Rust tests use the shared genuine effect harness to cover denied birth, low-item resume, initialized background and cancellation at intermediate points. AJV validated the fixture and PNGJS independently round-tripped the reference background. The independent check validates fixture expectations only. The drawing PNG compile-unit limits pass; Rust production and tests have not been built or run.

The remaining work is a funded, resumable path over node traversal, flattening, clipping, compositing and image decode, including typed retained owners and retirement. The current synchronous `paint_node` cannot be safely called inside this canvas owner as one paid action.


## Native claimed instance-close fixture

The claimed checkout test now uses a real `VcsArtifactApp` and mounted operation. It constructs and transfers the original funded custody, verifies page control and foreign Source rejection, and drives the real `PluginApp::close_retirement_demands` and `close_step` through the paid lifecycle wrapper. Its expected contract requires the segmented-close rung, a foreign-Source close refusal, nonzero paid checkout progress, and a final `Complete` receipt only after checkout and header are empty. SQLite independently read the shared receipt fixture (1, 1, 1, 0).

The fixture is authored but has not been compiled or run. The actual tests-17 companion needed the already existing local media package as a dev dependency. At 03:39:24 UTC the root Cargo.lock was reconciled with exactly that one dependency edge after comparing every parsed package row; SHA-256 changed from `b9f7aeafc5528954cd520b1068809fa19a6484b9c8de9a9ac75d85d07f9da495` to `9fe610f7c1d7371a7f736c8bda91929350c21b54d9abf006f134316ce5e91cc4`. `repo limits` now passes for tests-17. Full offline `--locked` Cargo resolution is still pending: the repo Cargo tool-query waited behind capacity and was cancelled before admission.

The browser drain now records cleanup rejection independently of the rejection value. Sink abort or source cancel may reject with an undefined reason, which previously looked identical to successful cleanup and could retire the export task. Both red cases passed after the fix.

The actor wire contract now shares a limit record among claimed metadata, signed browser handoff, and the renderer. The exact extent remains capped at 262,144 bytes, metadata at 65,536 bytes, and payload pages at 4,096 bytes. The JSON fixture now accepts the real output bound. The producer custody fixture restores strong/weak alias cases and anchors them in the actual Rust drained-close quote. All 17 focused Bun tests and 198 assertions passed with AJV as schema oracle in run 20261227T033904913Z-94928-f3ueu4. The new Rust alias test is uncompiled. Large Note exports still require the existing ordinary route or a separately qualified paged contract beyond the small claimed geometry bound.


### Funded band-to-RGBA output

`PaidBandCanvas` now admits output allocation and converts at most 256 premultiplied pixels per funded turn, charging the source pixels and output bytes. The conversion shares the exact `rgba_pixel` function used by the existing whole-image renderer. An original-effect handoff returns the owned RGBA band for the existing paid PNG band source, while denied handoff keeps the band in the canvas owner; cancellation retires partial output. Painting is not yet attached to the paid canvas and the Note route remains unchanged.

A source-linked four-pixel CSV/schema fixture includes transparent and partial-alpha cases. The ticket AJV/PNGJS oracle independently validates the fixture and expected bytes. Effect-harness Rust tests were authored for one-item conversion, denied handoff and cancellation during output, but remain uncompiled and unrun; the PNGJS check is fixture evidence only. The drawing PNG crate passes source limits.


## Claimed completion Source fence and production prerequisite

`complete_claimed_download_original` formerly validated the input custody but did not check the completion cell's own original Source. Claim publication, take and close now require the completion cell's bound Source. The unrun native fixture births a second completion on another Source and asserts refusal without consuming the original custody; the neutral fixture expectation was independently parsed by SQLite. Decl-app and tests-17 limits pass; no native compilation was run.

No production producer currently admits `OriginalDownloadCustody` and its held Source stock. Note PNG/PDF `saveDownload` produces base64 ordinary completion and its phase close currently drops render owners outside its paid cursor; it must not be relabeled as claimed. Generic retained command currently calls ordinary `complete_download`. A real raw producer must own and retire its phase allocations, establish and transfer an exact Source stock claim, and publish through the claimed completion only after a per-command host reservation is captured. Host metadata bit 8 is reserved in the coordinated design but remains unsent until that reservation exists.


### Note scene custody prerequisite

The actual `NoteScene` and `NoteExportLoss` types now derive the existing controlled-retirement contract. The source-linked test constructs real scenes from the nine shared Note scene cases and uses the original-effect harness to check denied close and eventual paid retirement. AJV confirmed the fixture shape and the Note render compile-unit limits pass; the Rust test is uncompiled and unrun.

This only establishes a typed scene owner. The current unlinked retained export work still replaces its phase on close and can drop scene, painter and output without paid retirement. Scene construction, drawing preparation and painting remain synchronous; no output capability or retained PNG producer was mounted.


### Funded layer traversal

`PaidBandLayers` now holds the original drawing under `ControlledRetirement`. Admission transfers the donor only under the original effect and retains it on denial. Each funded traversal turn checks one layer and borrows a visible root in source order; the borrow is tied to the owner. Its cancellation closes the drawing under paid retirement. The existing full and band rasterizers share the same visible-layer predicate, so this is a source-linked slice of their actual traversal, not another renderer.

The shared Note scene corpus drives an authored denial/identity/order/retirement test; a schema-backed drawing fixture covers hidden layers and denied/resumed stepping. AJV independently validated and evaluated four visibility cases in run `20261227T042441973Z-93766-a6s6xq`. Drawing PNG and Note render compile-unit limits pass. The Rust production code and tests remain uncompiled and unrun. Child traversal, geometry, painting, scene construction and actor phase teardown remain unpaid; the Note output route remains unmounted.


## Retained stock admission and cancellation fixture (27 December)

The unmounted `OriginalDownloadReleaseCursor` walks an original sealed, undrained, uniquely owned queue in paid turns and quotes its actual owned allocation capacities. `OriginalDownloadStockAdmission` retains the cursor while the caller retains custody and the stock slot: it transfers the exact Source stock into the slot and then into custody. Cancellation rollback closes an empty slot or attaches a resident stock claim to closing custody for the existing paid retirement path. Source identity, queue identity, and raw metadata are checked; a denied turn retains both owners.

The existing native custody fixture now exercises both ordinary handoff and cancellation after stock enters the slot, then drives the custody, construction admission, and decoder through their terminal close stages. The shared `claimed-metadata.json` records the expected transfer and quote outcomes. These Rust changes and assertions have not been compiled or executed; the fixture is not evidence of runtime success. `repo limits` passes for `semio-plugin-decl-media`. The retained Note JSON work and this handoff remain unmounted; bit 8 and ordinary download routing are unchanged. Exact command reservation, integration and native end-to-end admission and retirement remain required before publication.


### Funded child traversal

The existing `PaidBandLayers` owner now supports preorder traversal of one visible root. Each turn visits one group or leaf, or unwinds one parent, with source/path work quoted before access. It returns borrowed leaves and the parent affine transform calculated with the same composition helpers as `paint_node`. The owner retains the drawing on denial or typed depth refusal; the explicit depth ceiling is 128 and this route remains unadvertised. A denied turn and retry do not change the path. Painting each leaf still requires its own funded producer.

A source-linked CSV/schema fixture tests nested leaf order and group translation against an independently evaluated JavaScript tree; AJV and the oracle passed in run `20261227T043506082Z-48232-6dv4n8`. Rust effect-harness tests are authored for one-byte-short versus exact grants, original ownership, transforms, depth refusal and paid close, but are uncompiled and unrun. Drawing PNG compile-unit limits pass. The Note export route, capability flags and actor phase teardown are unchanged.


## Retained command Source and custody boundary (27 December)

`ArtifactRetainedCommandJob` now has dormant owned slots for its exact original Source loan and captured `OriginalDownloadCustody`. Its close ladder pays and returns those owners before the ordinary download/work/completion owners; a child Source completion is treated as pending until the entire job closes. Test-only entry points admit the exact job Source, admit a sealed original download into that Source, or accept an already-funded same-Source custody. No runtime command chooses these slots.

The authored `retained_claimed_source_loan_survives_cancellation` fixture checks denial, same-operation foreign Source refusal and cancelled loan retirement. `retained_claimed_download_retires_on_cancellation` funds an original three-byte download with an independently observed allocation, captures it with the loan and closes the real job. These assertions and the retained-command code are uncompiled and unexecuted. The previously unlinked fixture is now included by the part-4 root in `semio-plugin-tests-14-2`; `repo limits` passes for the retained-command, declaration-media and actual tests-14-2 compile units. SQLite checks only neutral fixture interpretation.

The dormant job state now also owns stock-slot birth, the slot and `OriginalDownloadStockAdmission`; partial-birth cancellation and resident-slot rollback run before custody close. The job cancellation fixture now covers before stock birth, partial birth, resident stock before attachment, and attached stock. A separate authored success fixture moves funded custody through the exact original completion, receives it back into the job, and drives paid close. These additions remain uncompiled and unexecuted. Still required: full authenticated command reservation; completion publication and matching mounted checkout; and native success and cancellation proof with actual allocated Source stock. Do not select claimed JSON or bit 8 until these routes are proved.


### Funded rectangle leaf

The retained drawing cursor can now claim its current leaf for a specific paid canvas and paint an unstyled closed axis-aligned rectangle whose transformed vertices lie on integer pixels. It validates the canvas extent and binds the operation to a unique canvas identity. A paid turn blends at most 256 pixels through the same source-over helper as the ordinary rasterizer; traversal and RGBA publication cannot advance while the rectangle is active. Unsupported styles, shapes and fractional coordinates remain explicit refusals. Cancellation requires paid close of both the drawing and canvas owners; the test also checks that a canceled canvas cannot receive another span.

The source-linked fixture and effect tests cover the existing band raster comparison, one-byte-short grants, single-pixel progress, wrong-canvas refusal, unsupported cases and mid-span cancellation. AJV/PNGJS independently checked the rectangle fixture (run `20261227T044634313Z-61472-nqzufl`), and the drawing PNG crate passes source limits. These checks do not execute Rust; the Rust parity/retirement tests remain uncompiled and unrun. Other path styles, curves, images, text preparation and full Note actor publication are not implemented in the paid painter, and no capability was enabled.

At 04:57 UTC the installed Tree-sitter Rust parser reported zero grammar diagnostics across twelve exact source files for retained job custody, original download stock admission, Note JSON preparation, drawing bands and the linked tests in 20261227T045721167Z-69187-0jblyy. This validates syntax only. Current job branches remain unmounted, and type, link and lifecycle evidence still need the authorized native build.

The grammar probe now verifies that it rejects an invalid control input before checking sources. Run 20261227T045926072Z-83043-bs830g passed for ten current loan, stock, custody, factory and fixture files. Compile-time ownership, capture integration and actual mounted cancellation remain separate tests.


### Funded styled rectangle fill

The paid rectangle path now accepts bounded authored fill styles and opacity, sharing `find_style`, `premultiplied_paint` and the pixel blend with the ordinary renderer. It preserves missing-style default black, no-fill and zero-width-stroke behavior. Effective strokes, fractional geometry, style names over 64 bytes and style tables over 16 entries are explicitly unsupported; a dirty canvas is refused. Lookup is an indivisible prequoted bounded action (at most 2,080 lookup work units plus the path quote), so a caller must be able to fund that action; resumable lookup is still needed for a smaller maximum work grant.

The shared fixture includes a partial-alpha fill over white. AJV/PNGJS checked the reference pixel in run `20261227T045130564Z-30058-wt6rt7`; Rust tests compare both unstyled and styled output to the existing renderer and cover exact-work denial, style defaults, unsupported strokes and lookup bounds. The final drawing files parsed without Tree-sitter syntax diagnostics in run `20261227T045944072Z-85731-sfkcgx`; this is not type checking. Crate limits pass. Native tests, full painting coverage and Note actor publication remain unverified and unmounted.


### Resumable style lookup

The fixed 16-style/64-byte lookup and 2,080-unit lookup quote were replaced by an ordered cursor in the existing drawing/canvas pair. A turn checks at most one candidate or a bounded byte span; it retains the comparison offset, canvas identity and original drawing across denial. It implements first matching name, missing-style black fallback and existing fill/opacity behavior without a name-length or style-count cap. Unsupported effective stroke restores the unpainted canvas, and cancellation requires both owners to close.

The source-linked fixture covers a 130-byte name, more than 16 styles, duplicate first match, missing name, Unicode and unsupported stroke. AJV and an independent first-match oracle passed in run `20261227T050833615Z-54001-qr47e0`; Tree-sitter syntax-only parse passed in `20261227T050833571Z-54002-wq3wzy`; drawing PNG crate limits pass. Effect-harness tests for one-item grants, denial/resume, wrong-canvas refusal and cancellation are authored but uncompiled and unrun.

The actual mounted outer interactive policy has 64 items, 1 MiB copy, 16 MiB capacity, 1 MiB release, depth 4,096 and 2,000,000 fuel. Each style comparison needs at most `16*(depth+2)+3` minimum work (2,083 at the cursor’s depth-128 ceiling) and `RECT_START_COPY+2` copy bytes, so it fits that outer policy; a nested actual loan may be narrower and is not yet verified. The current drawing cursor does not bind effect turns to the original Source issuer, and its test harness does not exercise a foreign issuer. Source-issuer fencing, real actor adaptation, remaining painting cases and native/browser parity are required before capability publication.

The final style cursor source parsed with zero Tree-sitter diagnostics in run `20261227T051147797Z-88725-4n4lmx`; the fixture oracle passed again in `20261227T051147826Z-88726-bogdu0`. These checks do not compile Rust.


The style cursor now separates candidate metadata and bounded byte comparison into distinct paid turns. It computes the complete work quote before touching the source, then performs one atomic effect; denied turns leave the candidate and byte offsets intact. A comparison turn handles up to 64 bytes when funded, and the fixture exercises one byte per turn. Source and canvas remain reserved until a match, explicit unsupported stroke, or cancellation. The final syntax-only parse passed in `20261227T051439614Z-28028-reweff`; AJV/PNGJS reference checks passed in `20261227T051439668Z-28027-kytocb`; crate limits pass. Native compilation and actual actor-loan/issuer proof remain outstanding.


### Source-bound paid drawing preparation

`PaidBandLayers` and `PaidBandCanvas` retain the issuer from the original Source effect on funded admission. Subsequent traversal, resumable style lookup, painting, output transfer and nonempty retirement require that same issuer. A denied admission leaves its drawing with the caller; a foreign close leaves both owners available for the original Source. The Note scene test `paid_drawing_and_canvas_reject_foreign_original_source` uses two `OriginalJobFixtureCaller` Sources to exercise admission denial, foreign work and close refusal, and original cancellation retirement. Shared synthetic effect fixtures issue authentic test Source tokens for the existing per-turn tests. No capability is mounted.

Tree-sitter source check run `20261227T052710898Z-94859-fb6ey4` passed for the two paid owners, Source fixture and Note test. The independent AJV/PNGJS canvas and style oracle run `20261227T052710948Z-94860-skh6k4` passed; it validates the existing neutral raster cases, not this new issuer policy. Drawing PNG and Note render compile-unit limits pass. The new Rust tests have not run or type-checked, and the Source fixture test is not a full mounted-actor test. Font glyph/path preparation remains synchronous and has no paid retained preparation owner; scene creation, unsupported painting variants, exact output custody, and mounted/browser verification remain required before enabling the capability.


### Font preparation and actual owner boundary

The current PNG preparation does not expose a paid, resumable font primitive. `🖌️render/🔠️glyphs/🦀️.rs::line_path` initializes a global face map via `CffOutlineFont::new` and `visit_glyph_names`, then calls `raw_outline` per character and appends every segment. CFF `visit_charset` traverses the charset synchronously; `raw_outline` runs its interpreter and normalizes the entire returned segment vector synchronously. Its fixed safeguards of 65,536 commands and 8,192 segments bound malformed input but do not expose a resumable paid turn or paid output custody. Splitting only the outer character loop would still leave those operations and first-use font map allocation unpaid. `PngExport::step` calls recursive `Prepare::node` for one top-level unit; text can process an entire line and image preparation clones and decodes the complete image in that unit. Existing progress between units does not bound those operations.

The next real integration owner is `✏️editor/🎮️commands/💾️save-download/🧵️work/🦀️.rs::NoteExportWork`: its Scene phase synchronously builds `note_scene`, then retains the scene and existing `PngExport`. The paid layer/canvas owners are not mounted there; its existing phase storage and cancellation do not yet provide their paid custody. A real mount must retain the scene and prepared glyph/image/path output through Source-bound admission, each paid work turn and paid close, as well as preserve the normal download behavior. The actor work is coordinated separately.

The currently authored paid painter accepts only a five-segment closed, axis-aligned rectangle whose transformed coordinates are finite integers within ±1,000,000, with no effective stroke. Consequently text and glyph curves, open and curved paths, stroked geometry, rotated or fractional rectangles, and image nodes remain unsupported by that paid path. Group traversal and matching fill styles alone do not make those leaves renderable. No font or production route change was made; capability stays disabled until complete parity and native/browser proof.


## Mounted Note factory and segmented JSON (27 December)

The production `NoteCommandJobFactory::build` still selects the ordinary Note command. A test-only whole-note JSON factory takes the actual `ArtifactOwnedToolJobRequest` and uses the same measured producer; the mounted operation's test-only driver retains the candidate through the real worker owner. The `note_claimed_factory_uses_the_mounted_request_and_original_lifecycle` fixture dispatches the real Note command into a mounted app, checks its resident request and shared ordinary queue, then selects this factory and observes claimed completion and instance closure. The fixture is authored, not compiled or run.

The claimed worker now births a separate exact-Source queue: typed command staging keeps an alias to the ordinary request queue, so that queue cannot satisfy claimed exclusive ownership. `NotePagedJson` uses the existing canonical `JsonBorrowedSinkCursor`, batches at most 128 bounded transitions, and owns at most one writable 4 KiB page before transferring it into the original queue. There is no whole-document JSON String or Vec in this route. Its cursor and remaining physical owners have explicit paid close. The bounded filename cursor preserves the existing portable name rule while inspecting at most 64 title scalars per turn. Claimed JSON advertises previews but explicitly declines checkpoint restore; the retained work contract now distinguishes those independently, with existing work retaining its previous default.

Authored filters: `note_paged_json_matches_independent_json_and_retires_mid_page`, `note_claimed_factory_uses_the_mounted_request_and_original_lifecycle`, and ignored large test `note_paged_json_exceeds_one_turn_release_without_large_backing`. Run through the admitted Note v1 test lane; invoke the last filter with the Rust test runner's `--ignored`. The tests cover compact-byte parity, serde JSON semantics, denied mid-page progress, cancellation, and a document larger than a 1 MiB release grant. None has been compiled or run. Python independently confirmed the six filename fixture cases and JSON page reconstruction; AJV validates the three shared filename, page and factory schemas. Page and metadata allocation are retained under the original Source effect before receipt settlement. The cursor batches up to 128 bounded sink actions per turn. Tree-sitter reports no grammar diagnostics and `repo limits` passes; none of those checks Rust types or runtime custody.

The remaining claim risk is distinct from page size: `take_original_scope_stock` moves the entire decoder receiving-scope loan and demands release stock at least the sum of queue allocations. In particular, the >1 MiB witness is intended to test only the per-turn page retirement path; it does not yet prove that a mounted claim can obtain its full aggregate release liability. `OriginalReturnBudget::claim_stock` and `top_up_stock` can reserve separate currencies from unheld Source stock, but the existing preborn slot has no bounded-claim mint/settlement interface. Run the exact mounted witness first; do not infer a failure or change the custody protocol without it. Keep claimed capability and host bit 8 disabled until native and browser evidence.
