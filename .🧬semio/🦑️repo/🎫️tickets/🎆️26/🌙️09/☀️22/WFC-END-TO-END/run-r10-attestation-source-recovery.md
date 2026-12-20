# Attestation support source recovery evidence

Sealed candidate `20261220T180927995Z-94084-rfh865` failed because the live `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts` lacks `roleClosureV1`, `RoleClosureV1`, and `SealHoleV1` required by its parent. At inspection the live file was 9,473 bytes, SHA-256 `8161cb25d9a2246120b02a641c5cb3aa20e06f5801becdf57d7f268c3fe76318`.

Read-only fleet mesh calls to `g1-m04` and `g1-m11` returned the same 14,261-byte file with all three required exports, SHA-256 `90d655c194f88482090d79cf5205769a90be7c31aad8478f36bf54492b5b8fb1`. The mounted content-addressed blob `/Volumes/semio-store/v1/blobs/90/90d655c194f88482090d79cf5205769a90be7c31aad8478f36bf54492b5b8fb1` independently hashes to that digest. The file imports only `node:crypto`, `node:fs/promises`, and `node:path` directly.

Among the latest twelve mounted journal segments of each of `g1-server`, `g1-m04`, and `g1-m11`, the newest event for that exact path is the server put at HLC `1797784134941-000000-g1-server` in segment `000000001489.jsonl`, naming the same newer digest. Older `g1-m04` events name the local digest. This bounded scan does not claim to exhaust every origin’s history, but two independent peer reads and the newest inspected server event agree with the verified blob. The exact newer file is recoverable; no source was changed in this audit.

The `repo fleet mesh reach` command selected the fallback sealed implementation and automatically started background promotion PID 95318 because the live tree changed. It was not stopped or modified here.
