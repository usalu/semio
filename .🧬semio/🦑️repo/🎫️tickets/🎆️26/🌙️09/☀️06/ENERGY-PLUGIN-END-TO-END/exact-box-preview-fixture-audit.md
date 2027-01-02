# Exact-box preview fixture

The three failures in 20270101T083700038Z-90608-wo8n5v were stale mock-result contract, not evidence that the worker received the wrong transform. The first failing comparison was the returned model matrix after fallback; its worker callback had already checked the expected relative transform. The fake response omitted cutterCount, triangleSources, edgeSources and edgeFeatures, so box-difference's current snapshot admission returned undefined and chose mesh fallback.

Updated only native-box.test.ts and native-box.json. The mock now supplies the current provenance fields and uses closed orthogonal voxel boundaries for the translated, dyadic and topology cases. Tests compare reconstructed triangle volume with neutral expected volumes and independently verify those volumes using polygon-clipping intersection and prism heights. Refusal cases additionally exercise invalid cutter count, edge sources and edge features. The original source ownership, cancellation and fallback assertions remain.

The same four-file focused suite now passes 15 tests, 144 assertions (20270101T084013041Z-9008-pwbdli). This test uses a mock worker response and independent geometric checks; it does not execute the native worker or prove its results.

- native-box.test.ts: 514d6064886cab833a1e33005364381cc0b693f2bf0aef3534214a79acdfb1fc
- native-box.json: 3d0dd236bb2c01531df0151d7282e0ba59ee903c898d7e6ec114579fd5003da7
