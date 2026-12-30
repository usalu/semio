# Clipboard imports and renderer fixture recovery

A TypeScript preprocessor scan across 158 ShellHelpers JS/TS files, including test directories, found only the assigned missing clipboard activation `📊️table-paste/🟦️.ts` relative import (`20261228T094241648Z-15486-0gbc81`). A bounded static named-import scan over 159 TS/TSX modules and 223 loaded files found five apparent missing time-travel test exports; all were scanner false positives because `history-test-support/🟦️.tsx` exports those names by destructuring. No other named relative export gap was established. This does not resolve package aliases or prove the full graph.

Two additional test fixtures were restored at the coordinator's instruction after authenticated peer checks `20261228T094350002Z-19220-zzftn1` and exclusive-create rechecks `20261228T094422338Z-20471-4p80fw`:

- Canvas2dHost `🧪️tests/🧫️fixtures/window-utility.json`: g1-m15 and g1-m21 payloads agree SHA-256 `7a57101a5a51b09a1a8bfd68a435ba7c9e913b8f1a38344a2971a2e43ae3cf34`; both touch test consumers match live SHA-256 `3d2429415ea56f5e5381151c6067904c5efb5d84d2650f0a8ce3ae291717342d`. g1-m02 had different bytes.
- Engine `🧪️tests/🧩️block-list-presentation/viewport.json`: g1-m01 and g1-m15 agree SHA-256 `8a88b0e35c9c22292ab345de90411d65117c994d3b1443dab3a369e87597f5fd`; both consumers match live SHA-256 `7fed4ce9ed7c5520ac357efe0eb142a263f2a25a7e144d4e5aecd8d51c487106`. g1-m21 held another payload with the same consumer; g1-m02 held a different consumer and payload.

Both writes used exclusive creation and validated both peer payload bytes and live consumer hashes at write time. No build or test was started, as requested.
