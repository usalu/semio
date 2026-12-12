# Cargo Diagnostic Drain Adapter Stage

Ticket-only `cargo-failure-custody-stage.patch` now has the extraction proposed in `cargo-failure-owner-integration-0607.md`. Its staged `buildCargoArtifacts` owner constructs `CargoDiagnosticDrainV1`; its Cargo stdout loop calls `stdout`, its stderr handler calls `stderr`, and its post-child `finally` calls `finish` before returning from the owned lane. The adapter parses Cargo lines and forwards compiler messages to the preexisting `BoundedDiagnosticsV1`, forwards stderr to the preexisting diagnostics function, and routes parsed errors and stderr blocks to the bounded custody writer. Unparseable output remains forwarded through the original diagnostic path; callback errors retain their existing propagation. Finalization reports saved, success or refusal without replacing the original Cargo error. It changes no admission, source validation, cancellation or lane release control.

The production owner preimage read at staging was `f2020e46b961044c354cda5ebbecd839fb27f74f21859343e5c191f73c9e3c69`, staged postimage `e803938275a9b32f73f2888d191df6c56a2d6a3dc5dafdfbed58ab432877965c`. Read-only `repo tools exec --light git -- apply --check` passed against the live tree in `20261210T061044196Z-16208-iyv9cs`; it did not apply the patch. Recheck preimage before any future application.

Managed lightweight fake-compiler run `20261210T061009268Z-13567-edd0gf` exercised the exact ticket helper bytes included in the new-file patch hunk through the actual adapter, passing a structured error, an unparseable line and a late stderr linker error in each case. It verified failed exit -> retained receipt; successful exit -> no receipt; real SIGTERM -> retained receipt; injected ENOSPC writer -> explicit refusal; one compiler callback and original stderr forwarding; and replay after deleting a mock lane. Two retained files existed, not four. The signal was exercised on this macOS host; cross-platform termination remains unverified. The injected refusal checks the adapter's error path, not an actual full filesystem.

Independent AJV schema/fixture validation of both persisted records after the managed run ended passed in `20261210T061035966Z-15431-uyl2gq`; failure receipt SHA-256 `c273b3bb0429ff99d24766480b5cfb73db0c9ebea0b03a692d6c2e5115ccc4b8`, cancellation receipt `1846b9ff29a385b97b9a6b733ab0e78ef3a98ae31eccd769d8d47be7db1c128c`. The prior lower-level bounded/collision fixture was rerun on the same helper and passed `20261210T061035966Z-15432-0prff1`.

These tests execute the same adapter source as the patch, but do not import the patched owner, acquire a real lane or image, run a native/typecheck, or prove interaction with full source-drift/cancellation machinery. Full registered owner integration still needs the actual admitted test fixture described in the prior note; the helper test cannot establish it. The managed run environment is inherited as previously checked. The records use ordinary run retention; they do not pin Cargo lanes. Existing limitations concerning process death before finalization, unavailable run storage, and unverified parent capability remain. No production source, daemon, or active build was changed.

Reproduce the fixture with `repo tools exec --light bun -- <ticket>/cargo-drain-managed-test.ts <ticket>/🗑️generated/cargo-drain-managed`; pass its printed run folder to `repo tools exec --light bun -- <ticket>/cargo-drain-oracle.ts <run-folder>`. The neutral fixture is `cargo-drain-fixture.json` and AJV is the independent closed-schema validator.

Fingerprints:

- `cargo-failure-custody-stage.patch`: `c54fa5c1c5c6b893944ae42ea3567feda911d765b912dfdd14e3241f6b9f2b71`
- `cargo-failure-custody.ts`: `d716e3ed0f9abbbe9991c9fce1cdb53aebe5ecf27b0285253c6b4889f6591422`
- `cargo-failure-custody-schema.json`: `b67153b14dbac49bf695d27f6965fc871c5e003581e373e776145fbba5191c97`
- `cargo-drain-fixture.json`: `82d8b54d7815d34a3c6282f9208273ba3815dfbaeeeb4e618602a6c78bc9a82a`
- `cargo-drain-managed-test.ts`: `0fc44b320f53b904df4ead6968530b327aa113745b239910b3a3f74ebcf708d9`
- `cargo-drain-oracle.ts`: `46d26949c73226600e98d0780a5215c38e588fc1232f301c19cd907a47348bd7`
