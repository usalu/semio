# No-Append Funding Refusal Recovery

Ordinary boot imported a missing refusal reader. Peer g1-m02 and g1-m21 agreed on the retirement contract bytes (SHA-256 `94cc894513d00dc1f7a2f5a8660667e0114aaf0fae25ee95e9089236141b64ef`); g1-m10 lacked the newer proof. The corresponding g1-m21 storage scope records contention before any journal append, and marks stale-child retirement appends before issuing them. The scoped changes were reconciled into the live files, preserving unrelated newer cleanup verification. The reader exposes only the original proof after the matching child scope joins and settles without additional failures.

Light consumer test run `20261220T145627695Z-71090-gj8ox1` passed 2 tests; real retirement contract test run `20261220T145655082Z-71843-nrtb07` passed 6, including a forged-refusal rejection and SQLite-backed bounded-settlement cases. The consumer test mocks proof issuance and no physical contention scenario was executed.

## Extracted Decision Owner Recovery

Foreground boot later found the extracted `💰️funding/🚦️no-append/🟦️.ts` owner missing. The live caller passes its own joined, failed, entered, append, closed and known custody facts. The g1-m02 owner provides the exact six-fact decision and has no imports; it was restored byte for byte with SHA-256 `11fdd29457b9e94a4e4b8c6d0d6e960bdbac0f2c3d55a588d1efbee434d0a887` from read `20261220T161608867Z-71521-bkvqsi`. g1-m21 lacked this newer extracted owner. Existing private scope and error identity checks remain unchanged.
