# Sealed a split-source preflight

Read-only source review of cut `/Users/ueli/.l/3f08/c/30a07f20bd73` covered the Lowpoly editor manifest and IO roots and the two split mounted-instance owners. The manifest crate declares its direct dependencies and passes the existing editor configuration into the builder. Both instance owners exist in the cut with matching direct dependencies; the app imports names actually exported by the archive-reference owner. The archive owner retains its unit-test JSON dependency. No deterministic fault was established in those bounded checks; this is not a Rust typecheck or a guest build.

An initial suspected missing `pack` alias in Lowpoly IO was **retracted**: the actual `semio-framework-pack` dependency declares `[lib] name = "pack"`, and its crate exports the used `snapshot` module. A standalone Rust failure that omitted this named dependency was not representative of the Cargo build. No live source changes were made.


## Live Hub lock and captured guest graph, 19:11 UTC

Managed graph-only Cargo run 20261229T184348350Z-59487-5448fh exited 0 with selected feature unification and wasm32-wasip2. It refreshed the live Hub lock with Puzzle 5D geometry-import. All 772 original external (name, version, source, checksum) pins remain unchanged. The graph contains 1,026 units, including 957 local units and 784 distinct local packages. Cargo returned a unit graph; this is not canonical source admission and emitted no source-boundary results.

Hub lock SHA-256: live 252808f4deef1e2d4ac90db3753ebd2ea52bd0a8c231cdd50d0c544d528aad34; sealed candidate a 53f4ef2167db99b3417a022338a93af5ac27c4669e7ea76e2a87465fbc79b3b5. Their path package inventories differ: live has 17 additional workspace packages and 14 common path packages with changed dependency lists; neither difference entails an external pin change. These are distinct source cuts; no sealed file was copied.

An advisory scan, run 20261229T191110475Z-55920-1zhhwx, measured the last 324 local graph units using their selected entry, feature list and target, the production Rust closure reader, repository default host/WASI cfg and the per-unit declared boundary. All 324 were readable and none exceeded byte, file or active-line limits. This is not a substitute for canonical admission: actual rustc configuration flags and generated ownership still require qualification. Above 90%: retained-command-operation 260026/262144 bytes; typed-ops 256875/262144; reactor-turn 255029/262144; job 253723/262144; window-config 252947/262144; DWG read-records 243289/262144; glTF model-snapshot 236175/262144 bytes and 3803/4000 lines; Lowpoly commands 3919/4000 lines; DXF snapshot 3707/4000 and DXF diff 3669/4000 lines.

The standalone Puzzle lock was restored after an explicit workspace update retained its 137 old external pins but introduced nine versions absent from the authoritative Hub or ZIP locks. The standalone lock therefore remains stale; resolving its versions was outside the authorized pin constraint.


## Standalone Puzzle external-pin evidence

Read-only metadata audit 20261229T191826359Z-30513-whq0im examined 196 workspace locks in the s, framework and hub trees. All nine versions previously unmatched against Hub and ZIP are present in the existing Puzzle 5D owner lock: arrayvec 0.7.9, cc 1.16.0, kurbo 0.13.2, memmap2 0.9.12, num_enum 0.7.7, num_enum_derive 0.7.7, smallvec 1.16.7, thiserror 2.0.27 and thiserror-impl 2.0.27. Every occurrence has the same registry source and checksum. Independently hashing the nine locally cached crate archives matched each Puzzle 5D lock checksum (run 20261229T191845013Z-34922-rk4cjn).

The previous managed update retained all 137 original external pins and added 267; the other 258 added tuples already matched Hub or ZIP. If Puzzle 5D is accepted as an additional authority, a new scoped managed update followed by a fresh full before/after pin and authority comparison can settle the standalone lock; the prior update was restored and no regeneration was performed in this audit.


## Puzzle workspace reassignment and lock check

While the managed Puzzle root lock update was queued, geometry-import moved from the Puzzle root workspace to the nearer Puzzle 5D workspace. The current manifest explicitly selects Puzzle 5D, whose member list includes it, whose workspace dependencies contain both pack and semio-s-artifact-stdio-zip, and whose Cargo.lock contains geometry-import. The Puzzle root now has five other members; its managed workspace update 20261229T191913579Z-36971-tkt1cf exited 0, adding three path packages with all 137 original external pins unchanged and no external additions. Live Puzzle root lock SHA-256 after that update: 45b07ea39266385fd0e224aad41f139fa50780044f9703f2e0024c5a27094c75.

Managed metadata --locked --no-deps completed for Puzzle root (20261229T192736762Z-44112-wzvnr3) and Puzzle 5D (20261229T192901810Z-48488-77o4d0), both exit 0. No-deps proves manifest/workspace loading but does not independently prove complete resolved-lock freshness. No compilation was launched.

Candidate a sealed cut selects Puzzle root as geometry-import owner, with both aliases present and geometry absent from that standalone lock. The current live source selects Puzzle 5D with both aliases and the lock entry. The separate snapshot c65556a5f2bd also shows the latter, but no receipt established that it is candidate b: b run 20261229T192525053Z-37598-lnk5zc had read its inputs and was awaiting capacity, with no sealed-inputs receipt yet. Its eventual authoritative cut must be checked from its own receipt.


## Live full graph advisory after candidate b

Run 20261229T202609744Z-78619-lh2djw scanned all 957 local units of the previously captured guest graph on the then-current live checkout. Every unit was readable, with no missing source mounts. The reader counted semio-plugin-instance-app at 262703/262144 source bytes, above its boundary by 559. Other close limits included semio-os-channel 3991/4000 active lines, store-engine 260999/262144 bytes, replication-history 260353/262144 bytes, retained-command-operation 260323/262144 bytes, and tessellation 3969/4000 lines.

The scan uses each recorded graph entry, features and target with the production closure reader and boundary policy, repository default host/WASI cfg, and live files. It does not evaluate actual rustc flags or generated-owner qualification, and the captured graph predates any newly added units; canonical admission remains authoritative. No compilation or product edits were performed.


## Candidate c sealed-cut source screening

Candidate c run 20261229T202540192Z-77385-g6tu95 reported the reused authoritative snapshot /Users/ueli/.l/3f08/c/56b5903039b7. Focused app scan 20261229T203935676Z-12775-3xba5f measured 235152/262144 bytes, 11 authored files and 2929/4000 active lines, with no missing input.

Full advisory scan 20261229T204004279Z-22500-cw4wkg measured all 957 local units of the previously captured guest graph against that sealed cut. All were readable, no mounts missing. One closure exceeded its declared boundary: semio-plugin-instance-typed-ops 263711/262144 bytes (+1567). Close limits included OS channel 3991/4000 active lines, store-engine 261092/262144 bytes, replication-history 260353/262144 and retained-command-operation 260323/262144. The probe used the production closure reader, recorded target/features and default host/WASI cfg, but not actual rustc flags or generated-owner qualification; the older graph cannot include newly added units. Canonical compiler admission remains authoritative. No compilation or product edits were performed.
