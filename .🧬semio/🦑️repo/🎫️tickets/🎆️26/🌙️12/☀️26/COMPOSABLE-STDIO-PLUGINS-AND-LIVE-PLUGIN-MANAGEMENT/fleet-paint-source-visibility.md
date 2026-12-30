# Fleet paint source visibility

The managed Cargo run 20261229T112354510Z-32836-0b93ql reported the old line on g1-m07 after waiting for the local cut. A targeted fleet mesh read of the worker checkout confirmed line 984 still contains `Some(press)` and the file SHA-256 is `40a7f8f683b5d8ac0014c3379b2a60827c20a01c4be4df126afa516b319f3949`. The local file contains `Some("press")` and its SHA-256 is `08c371fc55d40b5414394368990b4645e98d92f4e7b4127a33e2041e2951b281`.

The local unpublished edit report recorded this exact local hash as held back since 1798543068220, with g1-m18 winner matching the worker hash. At wall 1798543793172 the g1-m11 store attestation reported `sync:false`, `publishGround:unsealed`, and empty incoming and checkout queues. Replica source documents that a sealed-only daemon with an unsealed binary follows receive-only, and automatically rechecks the seal. A fresh cut therefore does not prove that local unpublished edits entered the journal.

The worker read shows a real checkout divergence; it does not independently exclude reuse of a failed receipt. No supported path-scoped release was identified. Do not seed, disable trust, or globally release quarantine to work around this. A local managed build can consume the local file while the replica seal issue is separately resolved through its supported owner. Recheck both the attestation and a targeted worker read before using a fleet cut.

## Sealed native follow-up

The shared store has the promoted darwin-aarch64 record with native SHA-256 `fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7`, source digest `e13d499a7060d1da740774c27e1b2a0114eadde899567bc6aecf284eaca4b527`, published at 1797831175781 and promoted at 1798425496577. Its sealed source snapshot contains one entry, the native binary, and a direct SHA-256 of the physical file matches the manifest. The local status already reports the same staged native SHA. This record exceeds the seven-day automatic upgrade age at the time of this check, so its existence does not establish a currently eligible automatic offer.

The current mesh adoption implementation tests the installed boot response for current/refused downgrade and skips restart only if that response exists and no native binary was staged. The examined snapshot carries no boot program, so the boot install result is null and this skip condition does not hold even when the binary staging result is current. Adoption of this snapshot therefore is not an ignored no-op; it proceeds to the restart call. It was not invoked. No conclusion that restarting resolves the unsealed state is supported by the read-only evidence.

The active daemon path resolves to the local staged native executable. Hashing that file directly also matched the sealed store binary (run `20261229T114333432Z-99074-8ohw9u`). The managed local release remains in progress.
