# Layout Conflict Wire and Preview

## Reproduction

The native Conflict Pack wire emits degraded edit IDs as `editIds`. The current React DiffView accesses `edit_ids` and throws as soon as the user selects a degraded conflict. A quarantined preview takes a separate path. Its decoded mutation envelopes retain exact Pack integer carriers, whose bigint values cause the current JSON preview to throw. The actual AppFrame codec, current report decoder and current DiffView formatter reproduced both failures in run `20261211T034104086Z-22813-wskkx6`.

## Staged repair

Version 3 of the ignored overlay contains 11 source pairs and their SHA-256 preimages. It uses a single exact clock decoder for the invocation and conflict reports, canonical `editIds` through the React projection, and a shared exact integer serializer for native WGPU JSON and indented quarantined previews. The TypeScript parser and source hash verifier passed all 11 pairs in run `20261211T034922614Z-42597-uyz1oa`. The syntax check caught an extra quotation mark in the earlier staged import paths, which the v3 materializer corrected.

The staging fixture ran the actual AppFrame codec against the v3 Pack and report modules and exercised the DiffView formatter extracted from v3. Six tests with 34 assertions passed in `20261211T034926752Z-42702-lakeia`, including native and portable JSON paths and the separate WGPU JSON regression. The React invocation clock and action handoff checks also passed. Python independently parsed the entire preview and matched all fixture fields and exact numerals in `20261211T034948800Z-43203-4ux1au`.

The overlay syntax and fixture runs cover the wire and formatter boundary. Full TypeScript target checking, a mounted React preview, and signed native product acceptance remain pending. The managed Rust Cargo metadata run `20261211T034403335Z-29283-htpxu9` is waiting for host recovery. The host showed 5.93 GiB free against the 13.5 GiB hard floor while governed reclaim was active. Shared source files were left untouched.

## Coordinator convergence

The four-second heartbeat and process probe confirmed that g1-m17 daemon PID 51211 was live at 03:49 UTC. The store reported ok, and the health sample was 231 seconds old. All 32 files in the local preservation manifest still matched. Peer convergence remains unverified. The fleet status sample at 03:50 UTC estimated 6,518,351 outstanding events for g1-m17 against its 2,000-event warning bound. The replica trust record still listed no verification and a failed round. No new daemon restart, forced recovery, or shared-source write was performed.
