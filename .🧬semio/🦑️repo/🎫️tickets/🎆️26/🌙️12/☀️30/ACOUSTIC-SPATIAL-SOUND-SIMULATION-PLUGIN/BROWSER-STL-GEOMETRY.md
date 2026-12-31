# STL exchange in the Pages editor

The Room geometry section imports bounded ASCII or binary STL and exports an outward-facing ASCII STL envelope. The room uses metres and Z-up. The importer accepts a closed axis-aligned rectangular envelope with two corner triangles per face. Import replaces the working room in one journal event, loads default acoustic settings and puts one source and one listener inside it. Undo restores the previous room. The same geometry scope is used by the native STL routes. [Native exchange](ARTIFACT-STL-GEOMETRY.md)

## Release verification

- The final 173,892-byte JavaScript bundle is in the Pages checkout. All 18 assets matched the published bundle manifest fingerprint `f4f9a3363490f6618e9325f6388644bbcb524443fa80e064acf7906dac5c0bae` (`20261231T162653900Z-19036-zc2gir`).
- All 84 app and artifact schema tests passed. The codec tests use the shared Rust geometry fixture and independently load STL with Three.js (`20261231T162752459Z-21747-alfqv9`).
- On the final Pages files, Chromium, WebKit and Firefox completed keyboard import, geometry updates, a real downloaded STL validated by Three.js, rejection of an open shell, and undo. The English desktop and German mobile runs passed the open geometry section's axe checks with zero violations (`20261231T162812102Z-22657-3c7qub`). [STL browser probe](stl-browser-probe.mjs)
- Chromium passed the full interaction and accessibility harness (`20261231T162717654Z-20012-z3dgtp`). Chromium and WebKit passed the offline reload, editing, worker and service-worker update checks (`20261231T162744149Z-20010-7vgs3n` Chromium portion, `20261231T162801725Z-22222-7wt8w4` WebKit).
- Firefox's test runner needs a scoped temporary home on this Mac. The early runs completed all browser interactions but failed during test-only cleanup. The probe now removes the inherited filesystem ACLs from that temporary directory before deleting it. The final cross-browser run exited successfully.

The native check `20261231T160903014Z-66329-kt9cu6` entered the compiler and is traversing framework dependencies. An executable Hub component, live editor exchange and native playback selection remain open. The native media export request and resource identity cannot receive or distinguish the editor's chosen pair today. [Native playback selection audit](NATIVE-PLAYBACK-SELECTION.md)
