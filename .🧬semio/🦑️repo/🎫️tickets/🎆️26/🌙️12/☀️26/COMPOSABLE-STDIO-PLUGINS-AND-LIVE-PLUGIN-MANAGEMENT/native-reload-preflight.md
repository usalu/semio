# Native reload preflight

The native kernel reader asynchronously supplies component bytes with a 256 MiB ceiling. `ProgramBridgeEntry::preflight_native_component` reads those bytes and compares their SHA-256 with the selected entry identity before publication. This does not compile, instantiate, or retain the guest. The caller must check cancellation between reads and before publication.

This validates availability and digest. Component structure and imports are checked by the native runtime when it compiles and opens an app. A separate native compile before replacement publication remains unverified.

## Activation pin

Native app activation used to take just a file path even after the selected bridge had verified a component digest. A changed file could reach the compiler between publication and its first activation. Ordinary app activation and native PDF intake now pass the selected digest into the kernel request as a fixed-size parsed SHA-256 value. The kernel verifies the exact bytes it will use for compilation and rejects a different generation before opening an actor or registering its document codec.

Node's SHA-256 implementation agreed with four portable cases covering an exact pin, changed input, malformed pin and truncated pin. The edited Rust sources parse. The production parser and hash function compiled in the isolated native regression harness, and its four generation-pin cases passed. A full native renderer build remains pending.
