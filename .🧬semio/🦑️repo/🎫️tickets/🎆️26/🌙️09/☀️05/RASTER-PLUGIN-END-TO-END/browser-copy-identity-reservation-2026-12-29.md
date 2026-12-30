# Browser document identity and blob-holder collision

## Actual ownership

The library currently chooses an injected ID before publication. `create` writes the catalogue through Store's created command; `copyVersion` and `duplicate` hold `browser:<id>` before their Store publication; `open` pins that holder before separate create and write operations; `purge` deletes Store state before acknowledging that same holder. The catalogue existence check in each Store publication is transactional, but the library's check/hold/ack is outside it and all identical IDs share the same holder string. Two library instances can both pass the precheck; the losing claimant's acknowledgement can release the winner's blobs. A list precheck, a random UUID, or acknowledging only after a failed commit does not establish exclusivity.

This is wider than library copy: `browser-store/🫧️images/🟦️.ts` derives the same holder for normal archive image pin/hold, and the DocumentLibrary shell also holds references directly for fresh-history/replacement. A Store purge followed by recreation of the same ID can race its delayed old acknowledgement. Folder browser storage has a separate holder function and key space; it must not be conflated without checking its callers. The blob cache and Store use distinct persistence operations, so there is no existing single transaction spanning both.

## Smallest coherent shared fix

1. Store owns an atomic `reserveCreate(id)` transaction which rejects a live catalogue entry or outstanding create reservation and returns an opaque reservation carrying a durable, never-reused Store-issued generation. The generation sequence is not reset by purge. Create, open, duplicate and copyVersion all use this same entry; no caller may acquire a document holder by unreserved new ID. Competing callers for an injected identical ID have exactly one reservation winner. Existing direct Store creation and duplicate entry points must enforce the reservation too, not just library wrappers.
2. The blob-holder identity is a namespaced pair of document ID and issued generation, never `browser:<id>` alone. Store commits that generation together with the catalogue/head/checkpoint/references, atomically consuming the matching reservation. The token must be verified inside that transaction, including exact marked checkpoint and held-reference subset for copyVersion. External blob hold/pin happens only after reservation and before publication. A failed operation acknowledges only its own generation holder; it cannot touch another generation even after recreation. Successful publication records only actually held references. Open must commit its catalogue, initial checkpoint and references as one publication, not leave a partial create if writing fails.
3. All image pin/hold and shell fresh-history/replacement callers resolve and carry the Store-issued current generation, and their Store publication checks it in the same transaction. An asynchronous stale writer can at worst repin its retired generation, never the replacement document. Purge atomically fences that generation and captures its exact holder, then acknowledges that holder; a re-created document receives a different generation even if the old acknowledgement is delayed. Failures after publication must not acknowledge the committed holder.
4. Crash recovery is part of the authority: abandoned prepublication reservations and purged generations retain explicit cleanup records. An owner may release one only after an established cross-tab/process liveness or exclusive-lock proof, and cleanup acknowledges only that generation. A wall-clock expiry or a missing local tab is not proof of death. A crash after external blob hold or after Store commit must leave a retryable cleanup/publication decision, with no active generation collected. This is a staged cross-store protocol, not an atomic two-database transaction.

The exact storage representation and public API naming must be coordinated with the existing browser image/folder ownership and recovery owners. A single per-copy random temporary holder with a final rename is insufficient: this blob port exposes hold/pin/acknowledge, no atomic rename, and the final `browser:<id>` collision and purge race remain. A Store-only reservation with unchanged ID-only holders also fails when a delayed purge acknowledges a later incarnation.

## Neutral cross-instance regression plan

Use two independent `browserLibraryV1` instances sharing the same real transactional Store and blob backend, with injected identical ID and explicit barriers, and distinct source blobs. Schema-first cases must cover: competing copy/copy, copy/open, copy/duplicate and copy/create; all schedules around reservation, hold, publication and losing cleanup; only one document commit, its exact proven archive and every held blob preserved. Capture holder IDs and verify loser cleanup cannot acknowledge winner generation. Add failure cases for partial blob hold, missing blob, Store quota, marked checkpoint replacement during hold, and post-commit notification failure; validate no leaked published partial state and no release of a committed holder.

For purge/reuse, pause old-generation acknowledgement, purge, create the same ID under a new generation and pin its unique blob, then release the old acknowledgement; new references and blob must survive. Also pause a stale image writer across purge/recreate and assert its old generation cannot publish or change the new one. Exercise each abort/crash boundary with a restart and an explicit live/stale-owner oracle, never a fake elapsed-time death. Check reference-union growth keeps only actually held references in the new copy. Validate the real IndexedDB transaction/locking path in two tabs in addition to an in-memory deterministic schedule, and test that cleanup records survive restart.

This is a read-only design, not an implementation or a browser pass. The current `copyVersion` remains unqualified for injected cross-instance identity collisions. No shared production source was edited for this audit.


## Ticket-only neutral schedules

The schema-backed `browser-identity-schedules.json` covers seven explicit barrier schedules: both contenders as winner, loser cleanup, pending purge with and without recreation, old-generation cleanup, and abandoned reservation recovery with a live-owner refusal. `browser-identity-sqlite-oracle.py` independently models serialized Store transactions, persistent generation sequence, separate holder and cleanup states, and a fresh SQLite connection for each operation. Abort/recovery first records retirement and leaves holder acknowledgement to a later step. It checks every expected refusal and final active/held/pending roster.

Ajv validated all seven schedules (20261230T000124220Z-62754-ciih5m), and the independent SQLite model passed them (20261230T000124230Z-62755-u7a77i). This is a specification model, not the browser Store, a real cross-database atomic transaction, or concurrent IndexedDB execution. The `live` value is an explicit test premise; a real owner must establish death/liveness through its existing authority, not trust this boolean or a timeout. No production source, compiler, browser or full snapshot was touched.


## Real-owner red collision law

The ticket-only `browser-identity-live-red.test.ts` uses the real `browserLibraryV1`, real `createBrowserStoreV1` and transactional memory record owner with two independently instantiated libraries, the same injected generated ID, and a barrier in a holder port. Both copies hold the same holder before either publication; one Store publication succeeds, the other refuses and acknowledges that same holder. After source purge, the winning document's image is absent. This is a deliberate red law: 20261230T001801388Z-98295-qrx35t failed at the blob-survival assertion after proving one winner and one loser. It is not a two-tab IndexedDB pass.

A complete live repair must batch the shared Store schema/transaction owner (`browser-store/🧬️schema`, `browser-store/🟦️.ts`), library owner (`browser-store/📚️library/🟦️.ts`), direct image ownership (`browser-store/🫧️images/🟦️.ts`), and DocumentLibrary shell's direct holder calls, plus their targeted tests. Existing `head-generation` is a saved-head/thumbnail witness, not a document-holder reservation; `BrowserLocksV1` is only a type in this Store and the library has no acquired cross-instance lock or exact-owner recovery protocol. Store and blob cache use separate IndexedDB transactions. The memory red witness demonstrates the collision without pretending these missing recovery authorities exist.

No coherent production slice can satisfy the requested exact-owner crash recovery while preserving every direct and indirect holder call by only changing `copyVersion`. A partial reservation API would leave live writers and delayed purge acknowledgements on the ID-only holder and could lose data. No production API or runtime edit was made in this turn.


## In-progress Store authority, not yet integrated

The schema now names an exact document custody record and a separate per-document Web Lock namespace. The lock helper issues a realm-local permit only inside its acquired exclusive callback; absent, busy, wrong and expired locks refuse. Store transactions reserve a monotonically increasing generation, activate that exact pending record with catalogue creation, and keep a retiring journal across reopening. A replacement is refused while that journal remains. Focused native Bun tests pass 6/6 in run 20261230T002756398Z-23744-72e16u; the locks there are deterministic test doubles, not a browser liveness witness. The existing independent seven-schedule SQLite oracle remains model evidence only.

This work is incomplete: old Store create, copy, duplicate, write and purge remain callable without the new permit; the library, worker and Shell still use the ID-only blob holder; no actual crash cleanup invokes the journal or acknowledges a generation holder. Thus the original real-owner collision remains red, and the added API must not be interpreted as a fixed or releasable end-to-end feature. The normal library suite was 16 pass / 6 fail in run 20261230T002528427Z-17341-jfm1ea; root independently reproduced the same six failures on sealed c07, run 20261230T002559242Z-18481-y3g07m. Editor/session ownership must precede custody, and target-copy operations must not take a second source-document lock.

The later Store slice adds fail-closed checks against unowned creation while a custody journal exists, exact active-generation archive writes, and transactional retirement of a deleted generation. Recovery can reacquire the target lock and retry an exact-generation acknowledgement; the deterministic lock-double suite passes 13/13 (20261230T003407578Z-40847-i65ied). The unreserved normal purge now also rejects a restored catalogue entry and invalidates the prior writer epoch; the existing real Store laws pass individually in 20261230T003417846Z-41365-by1379 and 20261230T003437612Z-42552-mrjmny. These successes do not establish browser-lock or cross-store cleanup behavior: the production callers remain unconnected, and the original real-owner collision is unresolved.


## Integrated successor and remaining witnesses

The library now acquires the per-ID custody lock, recovers exact abandoned pending/retiring attempts, and atomically publishes reserved creates, exact proven copies, duplicates and file opens. Duplicate publication compares the actually held reference roster to its source transaction and retries a changed roster. Purge requires a deleted active generation, invalidates the writer epoch, retains its retirement journal through the blob acknowledgement, and only then finishes the journal. The worker and Shell collaborators connected image pin plus archive commit within one scope; writer scope validates that the epoch was issued for that exact active generation before any pin. Store direct unreserved create and purge exports were removed, and unscoped writes/copies/duplicates refuse. The image owner requires custody, with a separate UUID-named temporary file holder acknowledged in finally; its namespace cannot equal a real document holder. Cross-realm UUID uniqueness is probabilistic, not a transactional reservation.

Current receipts: 60/60 custody/library/image laws (20261230T010354976Z-28299-dmwb4k); 5/5 actual portable byte-file custody tests (20261230T010319555Z-26366-s44qeu); 12/12 imported/previous tests (20261230T004633396Z-78630-3m4ogv); opening 5/5 (20261230T004846779Z-85337-hqghpk); strict isolated Store/library/lane/worker check (20261230T010126911Z-20412-zxsj9n). The missing-Web-Locks Shell startup reaches the existing unstored UI (20261230T005802189Z-12258-rs5odo). Audit separately converted the Store scenario and browser harness; root owns the archive-lane tests. The targeted DocumentLibrary components require their configured Vitest runner: Bun lacks their Vitest global APIs, and default Vitest discovery excludes the nonstandard filename. A real two-page Web Locks and IndexedDB proof is queued, not yet claimed.

The actual configured jsdom component runner exposed four deletion regressions. Unavailable deletion protection now uses the existing bilingual lock-specific refusal instead of generic storage failure. The undo fixture now returns the real guard result `complete`, allowing the existing focus contract to execute. The four targeted English/German laws pass in 20261230T010549169Z-34761-o8ii2o. Other component failures were assigned separately to root.

The strict Store cut is now active: obsolete unowned create/purge methods are absent; all archive writes require active custody, and duplicate/copy require reserved authority. The active image owner also rejects missing custody before traversal; unstored export uses its separately prefixed temporary holder. Post-cut custody/library tests pass 45/45 (20261230T010038576Z-18312-lrf83x), both image suites pass 15/15 (20261230T005601283Z-7690-7n8ixf), and the portable archive custody suite passes 5/5 (20261230T010319555Z-26366-s44qeu). Independent hostile-input law rejects non-string IDs (20261230T010643314Z-37497-dr8387). Shell startup without Web Locks reaches the unsaved-browser UI (20261230T005802189Z-12258-rs5odo). The temporary export holder uses random UUID uniqueness across realms; its namespace is disjoint from document generation holders, and normal completion/failure always attempts acknowledgment. A browser crash may leave this temporary pin until independent collection; no crash-safe temporary-holder liveness authority is claimed.


## Bounded background recovery

The live Shell starts a cancellable background journal scan after Store opens. IndexedDB reads at most 64 rows plus one continuation witness per page, with a validated exclusive key; the scanner yields between pages and after recovery attempts rather than per healthy document. Each candidate is rechecked under its own Web Lock against the exact observed generation before acknowledgment. Busy locks are retried, active records stay held, page hide pauses the owner, page show resumes it, and Store retirement detaches and stops it. A Store closing during the final journal read aborts before acknowledgment; already acknowledged cleanup may finish or remain safely retryable. A retired Store refuses further queries. The combined normal Store and custody suite passes 48/48 in 20261230T011711167Z-71412-8cbfd1.

The ticket browser preflight entry and runner now include real IndexedDB page-size-two continuation checks and a two-page liveness race: five abandoned attempts are reclaimed, a sixth held lock is retained, and page close releases that lock for later exact recovery. Its source typechecks in 20261230T011520604Z-66076-emdab6, but the live browser result must use a bundle rebuilt after the lifecycle changes; no new browser pass is claimed here.


## Release receipt and shared-source reconciliation

The real blob owner counts a successfully removed holder as `released` even when another holder retains the bytes; `retained` counts failed release chunks when quota recovery cannot complete their transaction. Recovery now validates the schema-backed typed receipt and leaves its journal intact unless `retained == 0`. The focused quota-result law injects the real retained receipt shape, then uses the actual Blob Store to prove a successful retry preserves another holder and its bytes (20261230T012028615Z-88301-8vcx70). The in-memory IndexedDB double cannot trigger a quota failure for this shrinking/moving operation, so that failure receipt is injected. Temporary file cleanup also checks the receipt, without claiming a durable crash-retry journal.

A concurrent workspace update replaced the library owner with an incompatible ID-only implementation while adding a legitimate `readBackup`/stored-file and cancellation feature. The owner was merged narrowly: backup and cancel-aware export remain, while creation/copy/duplicate/open/purge use the mandatory generation custody. Atomic file admission now respects cancellation before publication, and the real blob adapter forwards the signal (opening suite 6/6 in 20261230T012412830Z-8531-pqnl06). Combined custody/library/image suites passed 63/63 in 20261230T012314577Z-4501-mljasb; strict isolated Library/sweep/opening/browser-entry typecheck passed 20261230T012424987Z-9032-5fisst. A browser bundle built before those merges is not proof of the current source.


### Callable Web Locks refusal on startup

A manager that rejects the existing writer request with SecurityError previously became a viewer rather than reaching the unavailable-storage fallback. The handover owner now propagates recognized pre-callback manager denials as the same typed custody-unavailable result; a null granted lock still produces a viewer. The normal Shell port law proves an isolated fresh unstored editor starts and the existing archive bytes remain [8,6]; it does not restore the saved document. Standalone Bun receipt 20261230T013223771Z-40204-4zi111: 3/3 pass. Custody lock laws: 32/32 pass in 20261230T013237572Z-40884-nx51kh. The separate existing writer-presence law in that invocation timed out: its callback still expects an id although the current subscribePresence signature and implementation issue a no-argument notification; this is unrelated to the denial classification and is not counted green.


### Writer presence law

The typed production subscriber has no argument: DocumentLibrary uses it to trigger a fresh held-elsewhere query. No production consumer expects an identity in the notification. The corrected law receives advisory transitions, queries the actual owner function and checks the exact other-tab document set on acquisition and release while excluding its own held document. Together with the protection laws it passes 7/7 in 20261230T013341719Z-43759-yn6333. No production change was needed.


### Imported document framing

The schema defines canonical ASCII decimal length and a 16-digit ceiling; the reader scans only that width, checks safe exact extents against input, rejects malformed UTF-8/JSON and non-object headers as typed failures before accessing format, and retains newer-format classification. Fixture vectors are checked independently by Ajv. The original implementation reproduced a null-header TypeError in 20261230T014558659Z-81620-t3g3rd; complete Library laws pass 25/25 in 20261230T014714887Z-85738-3zsxgb, including valid documents with noncanonical prefixes and mutation while pinning is paused. Existing per-extent copies remain required: caller-owned Uint8Array is mutable while asynchronous pin and Store operations run, and the blob port does not promise immediate immutable adoption. No arbitrary content limit was added.


### Blocked IndexedDB opening

A blocked version request formerly remained pending indefinitely (red receipt 20261230T025134173Z-80176-ymnr40). The IndexedDB owner now returns typed unavailable on the blocked event; a late upgrade is aborted before schema writes and a late successful connection is closed. Normal upgrade and version-change notification remain covered. A language-neutral event fixture is independently checked with Ajv; real-shaped request tests pass 2/2 in 20261230T025158964Z-81553-257dzw. The test is a controlled request witness, not a browser-run claim.


### Deleted-documents keyboard panel

Closing the deleted-documents panel with a pending delete-forever confirmation previously retained the confirmation and reopened its alert dialog unexpectedly. Mounted jsdom reproduction failed in 20261230T042224649Z-57269-93axte. Closing now clears the pending confirmation while retaining focus on the panel toggle. The language-neutral fixture is checked with Ajv and SQLite, and the mounted test uses keyboard Enter and Shift+Tab via user-event. That test and the existing confirmation law pass 2/2 in 20261230T042314796Z-59660-ylf69p; no packed-browser run is claimed.


### Twin-document claim law

Broad mounted run 20261230T042342799Z-62064-qymjt1 failed because its old setup claimed nonexistent unreserved documents. The test now creates both entries through the real Library and exercises the Store with live active custody: another entry’s epoch is refused without a write, and the proper epoch succeeds. The existing program-binding rejection remains asserted. Focused mounted law passes in 20261230T042508420Z-66339-wd6pvv; the intermediary 20261230T042450107Z-65540-dpnjk4 reached the positive write but exposed a jsdom cross-realm typed-array assertion, corrected by comparing byte values. No production change.


### Save-state takeover single flight

The mounted save-state suite exposed four regressions in 20261230T043257332Z-88540-wmyb9p: duplicate takeover, missing disabled/pending state in both locales, failed retry, and unavailable lock without retryable feedback. The control now coalesces synchronously, announces localized pending status, remains disabled until the real Shell reopen promise settles, and permits retry on rejection. The takeover helper reports a current pre-claim denial as busy and releases an unused exact claim after reopen failure, including when selection has not changed. Two missing neutral identity fixture files were reconstructed from their existing explicit laws. Save-state plus takeover identity laws pass 30/30 in 20261230T043443936Z-93686-545pgr; full main/twin/stored-file mounted suites pass 69/69 in 20261230T043456049Z-94228-zekso7. These are jsdom tests, not packed-browser results.


### Packed deferred notice retry

The mounted notice red 20261230T044049375Z-11691-xqsw8u assumed the Retry action remained present after it issued a command. Current notice intentionally replaces it with a Dismiss action while awaiting the worker, allows cancellation, and ignores stale/duplicate events; a repeat activation of that same visible control dismisses the notice rather than issuing another retry. The corrected test asserts the actual action and one command. An additional mounted jsdom law checks Dismiss returns focus to the prior control, duplicate events do not resurrect the notice, and newer progress can reopen it. The existing neutral protocol vectors continue to be independently checked by Ajv. Notice tests pass 3/3 in 20261230T044142178Z-14304-ud3qnh; no product or protocol changes and no real browser run.


### Static-site core adapter

The generated shard embeds the static-site adapter and uses it with the real deferred coordinator, but no Pages route installer has been identified in the inspected live source. A focused local test injects the adapter’s owned response route, fails the first response for two distinct core URLs, retries one through the real scoped coordinator and cancels the other, checks exact URLs/open counts and isolated abort signals, then compiles and executes the real retried Wasm bytes. Ajv validates the neutral fixture and the engine independently validates/executes the reference bytes. Test passes 1/1 in 20261230T050452757Z-78694-e9qyto. This proves the adapter/coordinator boundary, not a deployed Pages producer or browser run.


### Installed static-site integration

The actual static-site installer was initially red because its core hook was absent (20261230T051108479Z-96184-6i7wn8). With the producer wired, the mounted installer, static adapter and deferred coordinator pass 3/3 in 20261230T051328260Z-3024-kr9w3a. Both plain Wasm and Node-gzipped opaque core use verified content-addressed split bytes, a first HTTP 503 followed by the same part, and the actual published-core decoder; results match direct independent Wasm execution. Unrelated and cross-origin routes are refused and ready is withheld while the decoded result is gated. A separate sibling covers cancellation isolation. This is a local simulated transport, not deployed Pages or browser evidence.


### Browser file-port cancellation restoration

The live frontend linker reported missing waitForBrowserFileV1. The caller also passed a signal to openBrowserFileV1, but its owner had reverted to a non-cancellable signature; the existing native-picker, fallback, read and already-aborted laws failed 4/7 in 20261230T051603521Z-10892-zfsysl. The owner now exposes the abort-aware wait and bounds each picker/read wait, removes fallback input listeners, ignores late results and preserves genuine failures. Eight file-port laws pass 20261230T051703518Z-13844-muzyia; isolated strict tsc passes 20261230T051710660Z-14286-e0fzhb. The mounted cancellation run 20261230T051639348Z-12653-9h7l3x could not load due to the separately owned missing solid-cut import; no mounted pass is claimed yet.


After restoration of the independently owned solid-cut source, the previously blocked mounted file-selection/portable-import cancellation subset passed 4/4 in 20261230T051827374Z-18106-7sq3lf; the complete main/twin/stored-file mounted suites passed 74/74 in 20261230T051804232Z-16959-5rx1l1. No source was changed for this rerun.
