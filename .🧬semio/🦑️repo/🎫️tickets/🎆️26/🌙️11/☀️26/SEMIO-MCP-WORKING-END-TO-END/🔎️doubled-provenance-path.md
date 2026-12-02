# Doubled provenance path in native-build dep-info base selection

## Symptom
`Physical provenance path exceeds 256 UTF-16 units (260)` for
`<crate>/<repo-relative crate>/link/🦀️.rs` while writing the Cargo provenance receipt of
`@semio-tech/os-plugin-native-transpile-rs:build:prototype`.

## Mechanism
`writeInvocation` (native-build/🟦️.ts) picks one `baseDirectory` per dep-info from `sourceOwners`
(every ancestor of the manifest holding a `Cargo.toml`: the crate, `🧰️framework`, the repo root).
A base is accepted when one relative source resolves to the target and every relative source resolves
to an existing file or a `canTransfer` source. The crate dir qualifies because a crate-relative source
(`lib.rs`) hits the target, while the repo-root-relative sources (`<crate rel>/link/🦀️.rs`) resolve under it to
`<crate>/<crate rel>/link/🦀️.rs`. Then `sourceFiles` feeds that path to `observe.input`, whose `path()` refuses it.

## Why the 15:36 canTransfer change is not the origin
`canTransfer(path, expected)` is keyed on the exact absolute path in the witness, so a doubled path is never
transferable on its own; it only skipped the existence check. It widened the hole (a doubled path that the
witness-agnostic test double or any over-eager transfer accepts is no longer rejected by `observe.kind`), because
validity then rested only on transfer plus the length check. The origin is that re-entry of a base was never
detected structurally.

## Fix
`reentersBase(base, source)`: a source resolved against a proper-ancestor owner lands inside `base`, so it is
owner-relative and resolving it against `base` doubles the path. For such sources the transfer shortcut is
disabled and the file must physically exist under `base`; otherwise the base is rejected. The length check
stays first. The rustc-cwd base (the owner against which the sources resolve to real files) wins.

## Test
`compiler dep-info never takes a crate base that re-enters itself ... whatever the checksum transfer`
in native-build/🧪️tests/🟦️.ts (witness double with `canTransfer: () => true`).
