# Stdio descriptor audit

Read-only inventory of the 13 authored stdio component owners. Each pair means component/🔣️.json and component/🛂️.descriptor.semio; presence and JSON metadata were checked, but pack content and semantic freshness were not verified.

| Owner | Pair | JSON app channel |
| --- | --- | --- |
| stdio root | present | 28 |
| pdf | present | 25 |
| cad | present | 25 |
| text | present | 25 |
| bim | present | 25 |
| office | present | 25 |
| semio | present | 25 |
| media | present | 26 |
| documents | absent | — |
| mesh | present | 28 |
| video | absent | — |
| image | present | 25 |
| binary | present | 25 |

Media JSON identifies semio:stdio-media, labels itself Stdio Media, and includes video apps. It does not reflect the current audio-only owner. Older channel numbers alone do not prove other semantic mismatches; a fresh describe and comparison is necessary. Pair presence alone does not establish that the pack matches the JSON.

Fleet mesh bounded listings inspected the media and video component directories on the 17 reachable other peers. Sixteen returned media JSON 970453 bytes and pack 347846 bytes and no video pair; g1-m12 returned an older-size media pair (911924 and 336351 bytes) and no video directory. These are size and directory observations, not content identity or authenticity proofs. The stale or unenrolled peers were unavailable. No matching current video pair was found at the checked paths; this does not exclude other paths or inaccessible peers.

No descriptor was generated, copied, or changed. Publication behavior and pack-to-JSON equality remain unverified in this audit.
