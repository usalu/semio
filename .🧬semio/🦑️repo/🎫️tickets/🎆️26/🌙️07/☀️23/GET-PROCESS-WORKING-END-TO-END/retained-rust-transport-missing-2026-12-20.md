# Retained Rust Transport Import

The live scheduler statically imports `../../🦀️test-rust/📸️retained/🚚️transport/🔣️.json`; the resolved transport directory and file are absent. It reads the imported `property` to classify retained Rust operations, affecting submitter isolation, no-cache behavior, recovery and worker loss handling. Removing the import or guessing a property would change those semantics.

The scheduler in retained cut `e670e795f8f5` predates the import, and the target is absent there. The previously named `e30105e5f36f` cut was unavailable at inspection. The exact target was absent from HEAD and from the checked top-level guarded replica-lost directories. The current retained Rust tree contains worker and receipt owners but no transport directory; a source scan found no alternate declaration of `retainedRustTransport` in the build tree. This does not establish that no authoritative copy exists on another replica.

The smallest sound repair is for the retained-Rust transport owner to restore its complete authoritative shared declaration and any paired producer/consumer sources, or for that owner to confirm and perform a coherent retirement. No exact JSON content or replacement path was established; no source was changed and no build was started. The scheduler file was modified at 08:01 UTC, after the older cut, so its author or fleet owner is the appropriate source of the missing contract.

## Fleet read follow-up

Read-only fleet mesh `read` returned the exact requested path from `g1-m02` and `g1-m10`: each returned 228 bytes with SHA-256 `f1cd60c83ecd3ce0694560253d41da5d3a404efbf1a8711ad1206d618fd842f6`. Their reported mtimes were respectively 1797739700837.9993 and 1797738843336.9268 ms. The raw base64 response is retained in the local repo run records `20261220T092122767Z-83552-n24kah` and `20261220T092140650Z-84223-igwpmx`, and the peer can be queried again through `repo fleet mesh call g1-m02 read` with the exact path in its request. Two matching peer files corroborate bytes but do not by themselves establish the folded authoritative head. No source was copied into the live tree.

Two further read-only peers, `g1-m16` and `g1-m06`, returned the same byte count and hash. The coordinator subsequently restored the verified `g1-m02` bytes through exclusive creation after confirming the destination absent, run `20261220T092227212Z-86181-3ijtni`. The scoped typecheck remains the validation of its full dependency closure.
