# Fleet frozen Cargo preflight — 29 December

Run `20261229T145818990Z-30246-czc1a9` is a remote Cargo-check request waiting for an eligible worker. Its scheduler reports g1-m08 working with a readiness message: `Internal error: Frozen release Cargo preflight failed: Frozen native operation catalogue differs from its authored catalogue (reference 2a68f332)`. That is a worker health observation, not proof this remote request executed on that worker or that its message describes the current cut there.

The local source owner `🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts:298–326,338–347` compares the frozen authored operation catalogue with the compact runtime document before the frozen repo-binary Cargo check. A mismatch raises `FrozenReleasePreflightErrorV1`, which the native fallback explicitly does not bypass. The preflight schema identifies `🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json` and `🗜️runtime/🔣️.json`; `🗜️runtime/🟦️.ts` defines the expected JSON compaction and newline.

A read-only local comparison at this inspection found the same class of drift in the live checkout: parsed `/flags/142/valueName` in the authored file includes `source-snapshots` and the runtime file omits it. This is one parsed-field difference; expected compact output is 248384 bytes and the runtime is 248367 bytes. It is an actionable risk for a new frozen repo release from those exact bytes, independent of whether the remote health observation is stale. It does not show that the already-running Sourcing component describe will fail: that operation uses its admitted repo process and a separate component source capture, not this repo-binary release preflight. The active component capture has not yet supplied its source digest in this inspection.

No remote action, build, process change or production edit was made.

The authored generator is `🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🟦️.ts:20–21`, runnable through the registered Bun tool. Its focused `⚙️operations/🧪️tests/🗜️runtime/🟦️.ts` checks exact compact bytes and newline, parsed equality, malformed input, and fixture cases against Python. The runtime file is declared generated in `🚉️land/🔣️.json:30`. The generator and tests were not run in this audit.

## Source custody and prevention

The land policy marks the compact catalogue generated only for the taken-back history exemption; it does not regenerate or check it. Its authored catalogue is separately a mergeable table. No generator contract names the compact catalogue as an output root in the current taxonomy. The release preparation publishes repo UI Rust inputs and then captures a source cut, settling Cargo locks there; it does not call the catalogue generator. The frozen check therefore remains the final byte-level defense.

The smallest early defense is the same read-only comparison before expensive release capture, with an actionable regeneration instruction. Retain the frozen comparison because the shared source may change while capture occurs. A coordinated landing should additionally compare the final merged overlay when either member of the pair changes and reject drift, rather than silently overwrite another worker; direct shared-tree edits still need the early release check. If regeneration is automated later, it needs an explicit owner, atomic source-to-output custody and source recheck before capture, not mutation of a sealed snapshot.

## Reproduced and fixed locally

The repository-owned compact catalogue test reproduced two failed parity assertions. Running its existing generator restored the embedded source-snapshots flag. The native repo release now also validates the working catalogue before compiler setup, generated UI inputs and capture. It still validates the eventual immutable cut independently before Cargo check. The new neutral stale-catalogue case reached capture on the old route and refuses early on the corrected route. The combined storage, compiler and catalogue suites passed 20 tests and 97 assertions. The remote Cargo request reached the scheduler but timed out without a worker, so remote recovery remains unverified.
