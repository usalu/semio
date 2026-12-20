# Machine identity source recovery evidence

The current `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` is 9,408 bytes, SHA-256 `6421e47aebefa693bc19a692a4de8b57cbdcc2230da7f99108594ffe732d38a0`, and does not export the fingerprint reader required by the signed release consumer.

Read-only fleet mesh calls to `g1-m04` and `g1-m11` returned identical 10,315-byte source, SHA-256 `6b9b4b69051447248c5d09266e4b686fb88af01bfe8a5b56705f0674674f2d9f`, including `readMachineSigningFingerprintV1`. The mounted blob `/Volumes/semio-store/v1/blobs/6b/6b9b4b69051447248c5d09266e4b686fb88af01bfe8a5b56705f0674674f2d9f` independently hashes to that digest. The source imports Node built-ins and sibling `../🧬️schema/🔣️.json`; the local schema SHA-256 `31f182eb0e34f13e2e260281fa50b7ba083622864f6e7b7a05c29e229b1d3b8b` matches the peer copy.

Among the latest twelve journal segments each from `g1-server`, `g1-m04`, and `g1-m11`, the newest exact-path event is the m04 put at HLC `1797772601839-000000-g1-m04`, segment `000000000140.jsonl`, naming the matching newer digest. An older server event names the live local digest. This bounded scan does not establish every origin’s history, but the verified blob and independent peer copies agree. No source was modified and no signing behavior was redesigned.
