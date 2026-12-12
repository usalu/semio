# IFC Parity Stage Custody And Admission

The requested candidate patch `🗑️generated/ifc-bcf-identity-sink-incomplete.patch` hashes to `11c4b5e8533880a23a6167e7033afc8059e1c1b58b7ca19995f72469a3111d4a`. Its 22 authored-file preimages all still match `ifc-bcf-identity-sink-hashes.json` at `20261210T223505169Z-22036-n42c41`; recheck immediately before any stage creation. The new parity test belongs to package `semio-s-artifact-bim-model-viewer`, target `ifc4`, required feature `testkit` (`20261210T223515157Z-22194-unzbqu`, `20261210T223525044Z-22381-m7bt7g`). Its assertion exercises IFC2X3 and IFC4, compares authored identities and full ordinary emitted bytes, checks one omitted wall and decodes the emitted wall identity. The actual Rust test has not run.

If a conforming stage is established and actual resources are admitted, the exact owner command is:

```sh
repo stage cargo <stage> --store=shared --configuration=prototype -- test --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml -p semio-s-artifact-bim-model-viewer --test ifc4 --features testkit identity_sink_matches_emitted_house_in_both_schemas
```

Require one actual executed matching test and its successful terminal receipt; zero selected tests is not a pass. Follow with independent IFC parsing and the mounted BCF tests before treating this as product validation. The smaller `check --lib` does not exercise parity and is not the requested substitute.

## Stage placement remains unresolved

`repo land checkout` takes a stage directory and the 22 exact paths, records each live base hash, and writes full checked-in source into both `<stage>/tree/<path>` and `<stage>/base/<sha>` (`land/🟦️.ts:155–170`). `repo stage cargo` needs that stage; its command schema has no patch input. Therefore a stage inside the ticket would violate the explicit prohibition on source copies in tickets, while an agent-created temporary stage outside the ticket conflicts with the instruction that temporary files belong inside the ticket. An outside short path is not a lawful resolution of both rules merely because the owner accepts it. No alternate owner-managed patch-input stage was established; no fake or symlinked stage was made.

The longest patch relative name is 127 Unicode code points / 199 UTF-8 bytes. Exact measured one-character stage `<ticket>/🗑️generated/i` produces a 248-code-point / 352-byte longest tree path and a 185-code-point / 217-byte base path (`20261210T223616155Z-23200-1nbqie`). The land owner uses a `<path>.<pid>.tmp` sibling during each atomic write; with a five-digit PID that tree temporary is 258 code points, over the 256-character rule. Source-in-ticket is independently prohibited regardless of length. A short owner stage at `/Users/ueli/Documents/semio/.cache/f/ifc` would be 40 bytes before `/tree/` plus the 199-byte name, but violates the temporary-file location rule unless an explicit owner-native exception is established. `repo stage` itself creates a separate checkout-owned short overlay below `~/.lv/o/<checkout>` or `~/.l/<checkout>` and limits the overlay root to 64 characters. It is not a Git worktree; it does not eliminate the preceding stage requirement.

## Capacity facts

`withStageOverlayV1` reports warm/cold and journal/full mode before synchronizing, but writes its synchronization manifest before overlay construction and before invoking the managed Cargo child. The inspected path exposes no pre-write estimate or reservation of physical cold overlay bytes or Rust action closure. Darwin attempts copy-on-write `cp -cR`, Linux `--reflink=auto`, and fallback copies; neither reflink success nor low physical commitment is guaranteed. The ordinary `repo cargo` child retains its own admission, cancellation and managed store, but it occurs after overlay preparation. `--store=shared` is not an entitlement to prior units, and no exact compatible cold peak or current cache hit is proven. Earlier measured host/Rust samples and the unmeasured IFC closure are in `ifc-sink-managed-stage-check-2156.md`; they are not current reservations.

No overlay, checkout, stage, compiler, heavy queue or build was started by this audit. A safe next step requires a compliant source-stage owner or explicit resolution of the stage location rules, then a contemporaneous broker grant and a demonstrated physical budget for both the cold overlay and exact Rust action; continue to respect the running browser publisher and the existing floors.
