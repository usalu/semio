# Compiler backing before release source capture

The fresh release route now checks the actual compiler backing while it holds the original lease namespace, before it generates Rust UI inputs or copies source. The check and the compiler writer use the same opener and case-mode validation. The opener checks the physical backing on both sides of reading case mode, validates the authored Darwin geometry on a sensitive backing, and closes its scope before the copy. The compiler independently checks again when it opens the store. A replay already owns a retained cut and uses the existing compiler checks when local production is needed. Cache adoption keeps its existing path.

The release route also validates the original checkout and publication placement before opening a lease namespace. A detached checkout is refused at that boundary, before storage resolution tries to treat it as another workspace.

| Verification | Result |
| --- | --- |
| `20261217T063639624Z-63743-78cjri` | Red before the change. Compiler refusal still reached UI generation and capture. |
| `20261217T063814528Z-64926-kuo4n2` | The new ordering passed. The wider suite exposed the detached checkout entering storage resolution before the placement guard. |
| `20261217T063903022Z-65563-c4ghhf` | 23 tests and 368 assertions passed under a 384 MB reservation. The suites cover SQLite ordering and case-mode reference checks, backing loss, close and body failure, actual lease custody, release ingress and strict source publication fixtures. |
| `20261217T063929608Z-65937-x7hr0q` | Live source preflight under a 256 MB grant acquired the current lease namespace and reached the production directory owner. The owner refused the case-insensitive backing. The preflight had no UI generation, capture, or compiler branch. |
| `20261217T063938507Z-66104-29wjzp` | Scoped diff check passed. |

The current host cannot run the release using that compiler backing. Older installed doctor output describes image-era paths, so the live source preflight is the stronger evidence for this condition. The full q9 dependency directory is retired and the read-only archive audit found no authenticated equivalent to use for a current full CLI metadata check. The signed release, current installed startup measurements, and cross-platform qualification remain open.

[Private qualification input](private-frozen-release.ts) · [Existing Darwin substrate proof](darwin-rust-child-selection-proof.md)
