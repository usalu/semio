# Cargo lock scope for the live Lowpoly and GLTF owners

Read-only census of existing Cargo.lock package entries. A lock containing an old parent needs Cargo to re-resolve its changed local dependency; workspace package membership and consumer dependencies are distinct. These are candidate workspaces, not a claim that every one is in the current release closure.

## Lowpoly mutation parent locks

- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock`
- `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock`
- `🌎️hub/Cargo.lock`

The artifact workspace now has all 27 member manifests. Its lock lacks `semio-s-artifact-lowpoly-lowpoly-mut-paint-content`, `...-mut-groups`, `...-commands-media`, `...-commands-paint`, and `...-commands-dispatch`. The bridge lock contains the mutation parents but not the command parent; Hub contains both. The new mutation parent manifests directly reference the two new mutation owners.

## Initial GLTF main-package census (superseded)

- `✏️s/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `🌎️hub/Cargo.lock`

The first census found only locks containing the GLTF main package. The live normal dependency is in `semio-s-artifact-stdio-gltf-model-snapshot`; see the corrected 34-lock census and exact foreign-consumer refresh below.

## Ordered refresh and preflight

The real dev preflight probes each selected ancestor workspace with `cargo update --workspace --locked --offline --manifest-path <workspace>/Cargo.toml`. After all in-flight manifests settle, the corresponding minimal Cargo-managed refresh is `repo tools exec cargo -- update --workspace --offline --manifest-path <workspace>/Cargo.toml` (without `--locked`), one workspace at a time: Lowpoly and GLTF artifact owners first, then the separate bridge/consumer workspaces actually needed, and Hub last; inspect each lock diff and rerun the original locked preflight. If managed registry data is missing, use the sanctioned online registry preparation before retrying instead of manually editing a lock. `--workspace` follows the preflight policy but may change more than the named local edge; review the resulting diff.

Read-only probes: Lowpoly bridge explicitly requested adding the two mutation owners (run 20261227T083048775Z-91122-uwew4h). The Hub probe stopped first on missing offline `neo4rs 0.8.1` (20261227T083048822Z-91123-vlgodx); Lowpoly artifact on `dxf` (20261227T083048833Z-91121-t44849); GLTF artifact on `json` (20261227T083048775Z-91124-umkb7v). The parent environment had no explicit CARGO_HOME; whether the repo cargo tool overrides it was not established. These failures do not prove any lock current. The preflight classifier treats only Cargo stale-lock markers as stale and can silently omit a warning on these earlier registry failures. No locks were written.


## Corrected GLTF snapshot census and applied foreign edge

A complete live scan found 34 existing locks containing `semio-s-artifact-stdio-gltf-model-snapshot`. The GLTF and Lowpoly artifact locks had already received the edge; Hub and the Lowpoly bridge were reserved for their active owners. The remaining 31 non-GLTF/non-Lowpoly/non-Hub consumers were refreshed by explicit request (run 20261227T085002897Z-45566-ldiwp1):

- `✏️s/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock`
- `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`

Each change adds only the snapshot normal-dependency entry and a path-package Draco row with name/version and **no dependencies**. Snapshot's three extra development dependencies and Draco's `serde_json` development dependency belong to their own workspace lock, not foreign consumer locks. The independent Cargo foreign-workspace oracle confirmed this exact row and omission (run 20261227T084948351Z-44859-rifx76). Every staged lock passed complete TOML package/metadata comparison and reverse-text byte identity; live bytes were rechecked immediately before atomic replacement. A second dry run planned zero locks (20261227T085145040Z-49823-7qw408). The independent repository graph verified the changed edge and package in three representative workspaces (20261227T085110428Z-48320-nx2dob). A WFC bridge locked offline probe still failed on unrelated pre-existing lock drift (20261227T085122866Z-48874-5z49hv); these focused changes do not assert global lock freshness.

## Preflight resolver availability

Preflight now distinguishes a verified current lock, a Cargo-proven stale lock, and an unavailable offline resolver. An unavailable resolver is a non-blocking warning and the existing static owner-graph checker can independently add a stale warning. Neutral case tests, a Cargo-generated local dependency oracle, and cancellation tests passed (8/8; run 20261227T085416662Z-57325-yd5ztz). Run managed registry preparation and retry the locked resolver when unavailable; do not treat unavailable as current.
