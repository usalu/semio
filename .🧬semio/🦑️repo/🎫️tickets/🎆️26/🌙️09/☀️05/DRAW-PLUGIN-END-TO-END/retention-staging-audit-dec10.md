# Retention Staging Audit

The current instance stager publishes a mutable component directory and deletes its previous directory after replacement. Its receipt row contains the component digest alone. The shared receipt uses a digest combining that component digest with a support digest, but support enumeration is limited to the configured vendor and shard directories and one external font asset. Descriptor and transitive served-path completeness remain unproved; neither digest should be exposed as the address of a complete retained generation yet.

The browser inventory rejects symlinks, non-regular files and hard-linked files and applies bounded entry, byte and path grants. However, the current activation digest inventories paths and then separately uses stat and createReadStream; it does not use the descriptor identity and extent rechecks provided by the adjacent inventory fileDigest primitive. A retention staging contract must address concurrent path replacement and verify the actual staged closure with descriptor-bound reads before publication.

A complete implementation still needs a single verified closure that includes the descriptor and all reachable support, full physical path-bound admission, atomic publication under the existing writer gate, and an owner that retains all committed generations while the server is alive. The pointer, stream acquisition and guarded HTTP route must all use that same identity. No partial route or mutable support retention was added. No test or native build was run in this audit.

## Exact Activation File Reads

Activation hashing now reuses the existing descriptor-bound browser inventory reader. The visitor frames the read with the held descriptor extent, streams chunks under the existing bounded slot, and only returns after rechecking descriptor and path identity and exact extent. The neutral before-core fixture retains its independent Python framed digest. The pre-change digest accepted a hard-linked core through the direct activation map, then the new code refused it. The serve-instance suite passed 12 tests and 110 assertions; its long Chromium case was skipped at the default level. The held Draw artifact's production hash matched the previous framing at `a40b99ff24ff3370797e305917835e7d14253aa5c91fc676712db8d75e9a5f27`.

This change verifies the bytes that existing activation inventories already name. It does not expand the support closure or publish an immutable generation URL.

The browser publication test had drifted from the current grouped artifact reader and failed with a missing port. It now supplies grouped file facts and calls the real inspected receipt verifier, including a tampered staged core digest that refuses receipt publication. Browser receipt and stage-key suites passed 4 tests and 41 assertions. The test still substitutes lightweight publication ports; it exercises the actual function body and receipt check, while the serial component build exercises managed I/O.
