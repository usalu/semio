# Component 638b1c Browser Verification

Model SHA `638b1c9a9e0222bec3905ce91db9b91ab8f4cd47adcdf04f25ffb67ee726fc77`, streamed from 165,076,399 bytes and matched receipt. Strict preparation refused the following four changed sources; the recorded/live hashes are below. Diagnostic stale override was used.

- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs` — recorded `9fe3c7034764fc967f37890d874d25682a75ddfe1c0099525aa9995a10ae8cc5`, live `20dc82c52504a1fae21daaa62095cda16f37c6c2b2696ffa0dd08aad8308a64d`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🦀️.rs` — recorded `40f40ca936e07e3c4feeecdbe604d9321eff2592ffaecf071eda6bd84ac17c5d`, live `8e0b577562c0744d4bf32b578e2034036d8e216974452635e54edbde7f59677c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs` — recorded `36c9b63a2a09f562f801369ef7b37f73b5fdf43eb44dabc754e81b15ebe44f8f`, live `1e7e39dc1a550d0c722fae9f78e9c5ead9198ef1a1f6b5f77c79964d443e8e74`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` — recorded `f119a9304ae0bdd2ad3cd2cd2691398065a2e3ea79e52575dfb4c9860123a7e5`, live `6bc19d520644fb1491991fdb137f59a1910918f0e3cbdc602a61cafb8fda4be2`

The served component, descriptor and all three core hashes matched before and after each separate probe on port 6064.

Standalone transparent 24×24 PNG passed in 30.659 seconds including boot: 431 bytes, 24×24, 576 nontransparent pixels. Worker op448 emitted `downloadMediaExport`, a segmented 576-byte base64 chunk was read, and sink close completed. Its sampled worker stage changed from initial to background; those samples reported work=0/zero physical receipt despite eventual completion.

Standalone PDF passed in 56.795 seconds including boot: 3,447 bytes, PDF 1.4, MediaBox 200×200; independent PDF.js parsing and painting confirmed 200×200.

The two attached-Demo diagnostic sections did not reach export: their prelude incorrectly waited for a saved-status indicator before a mutation and timed out after 60 seconds. Both folders did get a nonempty 1,124-byte event log. This is a harness failure, not an attached export result. The helper now uses the canonical visible Detach witness and initial event-log check; this change is unverified. Canonical en/de Editor remains queued.


## Canonical bilingual editor

The unchanged canonical browser acceptance passed in English and German against component SHA `638b1c9a9e0222bec3905ce91db9b91ab8f4cd47adcdf04f25ffb67ee726fc77`, on port 6064. The attestation `🗑️generated/attestation-wd-editor.json` records the same model, semantic descriptor and three served core hashes before and after each locale. Each journey covered blank, example, copy/paste/cut, folder attachment, PDF export, rectangle, undo/redo, persistence and reload. The German reload screenshot was visually inspected: the restored drawing and layer panel are visible. This remains a pinned diagnostic activation after strict preparation refused the four recorded source differences.

The strict-first default PNG bracket was queued after editor acceptance; active native and graph capacity reservations prevented admission. The fresh Viewer runner was prepared for the same pinned model and checks, with serial browser execution.


## Default PNG export

Strict-first `wd-default` activation again required the recorded pinned diagnostic override. Both standalone and attached Demo timed out waiting 90 seconds for a download; attached had the positive Detach witness and event log before export. Total section times were 156439 ms and 138546 ms respectively, with no navigation during either export. All before and after checkpoints matched the pinned component and the three served cores. Standalone worker diagnostics contain 12502 events: early worker stage `initial`, sampled `raster` after approximately two seconds, and last retained samples still `initial`/`raster` with zero reported work and retained-clone receipt, `outcome=false`. Attached recorded 10818 worker diagnostics and also no download. Retained sampling cannot exclude short intermediate stages; it does not establish an output/base64 gate. Details are in `🗑️generated/bracket-wd-default.json` and the respective probe reports.


## Bilingual Viewer

English and German Viewer journeys passed on the pinned component: initial Editor, Viewer display, wheel zoom, and return to Editor. `🗑️generated/attestation-wd-viewer.json` records matching model and three served core hashes before and after each locale. The German zoom screenshot was visually inspected and shows the enlarged drawing.


## Default PNG actor receipts

A separate pinned standalone run again timed out waiting 90 seconds for download. Its model and served core bracket matched. The first observed `exportDocument` diagnostic was at 09:26:19.151 UTC; the dispatch hook did not fire, so this is an upper bound on dispatch time. Actor-wide cumulative receipt samples immediately around it were 09:26:18.419: 5,028 receipts, 1,102,204 Work, 34,340,797 copied bytes; and 09:26:20.424: 5,389 receipts, 1,182,774 Work, 39,924,350 copied bytes. At 09:27:48.623 the totals were 23,051 receipts, 2,445,919 Work, 45,750,515 copied bytes, 73,343,616 retained capacity bytes and 65,058,521 released bytes. Thus the later 88.199 seconds added 1,263,145 actor-wide Work units, about 14.3k/s; this establishes actor activity but does not attribute work to export or eliminate an export-specific stall. The full report is `🗑️generated/wd-receipts-standalone/report.json`. Some snapshots exceeded the existing 8192-byte cap; final totals above were extracted from the retained JSON prefix. The opt-in receipt instrumentation has since been narrowed to five spend totals and the current grant for future comparisons.
