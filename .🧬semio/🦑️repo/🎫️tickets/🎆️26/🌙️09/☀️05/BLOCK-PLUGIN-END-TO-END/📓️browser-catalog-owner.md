# Browser catalog custody after actor completion

The Shell test `the $app $input keeps catalog roots after actor completion until durable coverage` exercises Puzzle 3D and 5D declarations through picker and drop. It uses real ZIP validation, staging, byte-tree reads and the JS Shell owner path with an IndexedDB double, and a simulated direct actor completion. It verifies the staged holder survives incomplete durable reference coverage, transfers to the document's durable holder only after all tree hashes are covered, preserves exact asset bytes, and then cleans up the durable holder. Managed scoped Vitest run `20270101T130011413Z-77004-pubsny`: four passed. This does not execute a signed reducer, a mounted Puzzle WASM, or a real browser persistence save; actor completion and durable index publication are simulated. Prior ticket Chrome harness tests real IndexedDB separately.

There remains a concrete unresolved no-op custody case: 5D `Puzzle5dCatalogFileWork` may finish successfully with only a localized notice on invalid/capacity refusal, after Shell submits the selected catalog's roots. The Shell discards those roots for explicit rejected dispatch or terminal fault, and otherwise only retires when the saved document covers the entire tree. A successful no-mutation completion has neither condition, so its temporary holder can persist; weak owner tracking has no independent cleanup receipt. A safe correction needs an exact operation/reducer proof that the submitted references did not land (or an explicit guest refusal contract). Releasing roots on a generic successful response, an absent saved hash, or cancellation could destroy an in-flight or unsaved accepted mutation.


## Staged 5D refusal

`Puzzle5dCatalogFileWork` now returns app-origin typed operation faults for early staged catalog capacity and invalid payload failures. Its importer does not publish artifact mutations before the merge completes. The app manifest declares English and German notices matching the previous notices. Ordinary nonstaged failures retain their prior notice behavior; no generic successful completion is treated as a no-op proof. Existing Shell terminal-fault handling releases exactly the staged files already claimed for that operation.

Two focused Shell Vitest cases passed (`20270101T130345040Z-90974-uab1xq`) using the real staging/IndexedDB double and a simulated app-origin terminal fault: each holder is released and the English declared notice is shown. The neutral `🔣️refusal.json` also drives an independent Ajv diagnostic-schema check, passed (`20270101T130451239Z-95248-argrcr`). The Rust source tests now cover the fault codes and a mounted app test asserts unchanged snapshot on both refusals, but those Rust tests and a real guest/browser signed terminal have not been run. Other possible success-without-reference cases require separate evidence and are not claimed solved.


## Already durable catalog reimport

An idempotent catalog import could stage a temporary holder after the last `documentArchiveHeld` event even when the exact tree was already in the document's durable reference roster. No later save event was guaranteed, so the temporary holder remained. The browser Shell now performs the same exact-owner, live-browser-binding and full-tree durable coverage check after a confirmed successful catalog operation, for direct actor and owned operation routes. It keeps roots when the roster is incomplete or owner/binding is retired, and preserves existing rejection handling.

The 3D/5D picker/drop test reproduced the extra holder before the fix (`20270101T131654261Z-43889-tqr0b9`). Ten scoped Shell tests passed afterward (`20270101T131820642Z-49576-14inn7`), covering already-covered roots, partial coverage and staged fault cleanup. The added test uses the real staging/IndexedDB double and independently checks every tree blob with noble BLAKE3. Actor completion and the durable roster are simulated; no mounted WASM or real save is claimed.

Coordinator reran all 74 React Shell document-load tests after the already-durable idempotent import fix. All passed in 20270101T131915528Z-53315-v2w970 under the repository test policy. The signed actor and archive remain test fixtures in this suite.


## In-flight readiness for archive receipts

A later review found that an archive event for the same document could inspect an old durable roster while a newly submitted catalog was still in flight. All tracked owners had previously been immediately eligible, so the event could release that catalog's temporary holder before its operation completed. Catalog claims now remain ineligible until their own confirmed successful terminal. Retirement snapshots the eligible entries before awaiting the roster and rechecks readiness and membership afterward, preventing an old roster read from absorbing a holder that becomes ready mid-read. Explicit refusal still untracks and releases its own files.

The neutral `catalog-ready.json` law reproduced the asynchronous race before the fix (`20270101T132148557Z-63898-dj9s27`) and passed after it (`20270101T132214050Z-65773-pomdg0`). Three scoped byte-file tests passed together (`20270101T132313365Z-70007-c3yvs0`), including real tree pins and independent BLAKE3 checks. Two additional Shell tests hold 3D/5D actor completion while a simulated archive receipt arrives; their managed Vitest attempt `20270101T132240605Z-67756-xj3j78` was killed by the host memory warden before tests ran. No mounted-WASM or live-browser terminal claim is made.

After the readiness change the coordinator confirmed all six focused Shell tests in 20270101T132443679Z-76135-khlw9w. This includes both 3D and 5D pending-picker archive receipt races plus already-durable picker and drop paths. These are Shell tests with simulated signed actor and archive outcomes.

The full React Shell suite, including both new in-flight retirement cases, passed 76 of 76 in 20270101T132509256Z-77622-k0ndb3.


## Reopened World3d retained mesh source

A focused Bun test `🧪️reopened-catalog-world.ts` stages a neutral triangle GLB using the actual byte-file staging API over the IndexedDB double, holds the complete tree under a simulated durable document owner, releases the temporary pick, then reopens a separate store and resolves the saved URL with the actual World3d `byteFileSources`. The exact bytes and all triangle coordinates match the independently parsed Three GLTFLoader output, and noble BLAKE3 validates the source claim. Run `20270101T132858162Z-93226-ilxdm2` passed. The persisted URL and durable hold are simulated; this does not execute Puzzle placement or a signed save.

The installed-Chrome harness `🧪️block5d-catalog-chrome.ts` was extended to perform the same World3d byte-source reopen and independent geometry parse with real IndexedDB and a 270,000-vertex GLB. The browser bundle built (`20270101T132756454Z-88936-omxxa3`), but Chrome was not launched after the repo capacity report showed warden `danger` and negative headroom. It remains unverified. Existing 5D app save/reopen source law checks placement, selected URL, and snapshot byte-root discovery, but its Rust test remains unrun.

Coordinator reran all 76 Shell tests after initial physical-custody wiring. All passed in 20270101T133745553Z-34665-0s9wci. The later exact-store fixture also validates the final bounded self-reaffirmation design against existing document-owned pins.

The final physical-custody refinement passed all six focused Shell tests in 20270101T133845528Z-39003-xuxfkb after the exact-store test advanced to bounded doc-holder reaffirmation.


## Saved index versus physical holder

The previous index-coverage rule was insufficient: a browser save can deliberately record a missing root without pinning it. If that same root arrives later as a picked catalog, index-only retirement can release the only physical copy. A real browser-library/custody and IndexedDB-double reproduction failed before the fix (`20270101T133439280Z-21532-65kmjx`).

Retirement now requires a physical custody callback; absence of the callback or inaccessible custody leaves the pick held. The browser library obtains the exact active document lock, rechecks its saved roster, and validates each file's hashes in batches of at most eight using idempotent `hold(documentHolder, hashes, {sourceHolder: documentHolder})`. The pick is released while that lock and exact document holder remain live; no transient proof holder is created. Both archive-event and confirmed-import retirement paths use this proof, and in-flight readiness remains independently required.

Three focused Bun tests passed (`20270101T133931063Z-42568-3rxze8`): actual save/reopen with World3d and Three GLTFLoader, missing saved root with two same-root picks and a retired owner, and a multi-chunk tree with the batch ceiling. They use the actual custody, browser library and blob-store logic with an in-memory record store and IndexedDB double, not a mounted Puzzle reducer or real browser save. Three byte-file helper tests also passed (`20270101T133710727Z-32023-mr67nb`).

After signed protocol v29 reconciliation, the full managed React Shell document-load suite passed 76 of 76 in 20270101T140038311Z-32079-hzf43a.
