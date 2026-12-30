# Reconciled source owners

`np` is an isolated, unlanded two-file stage. Its manifest SHA-256 is `16366a3864e95a03e1610e51480b4627cc0eeb398e1d1177e8a4077c01349937`. It preserves the exact accepted mu scoped-cancellation change and the peer readiness reexports in job context, and the exact accepted mf frozen-source work and the peer invocation-capabilities publication change in Wasm policy.

| Owner | Current live base | Accepted postimage | Reconciled postimage |
| --- | --- | --- | --- |
| `🧵️job/⏱️context/🦀️.rs` | `e0771832617294f658c6162297eeea580003f2614e6b4dd3d19004ba2369154f` | `a56f85328871a14f33fb8c54209195b5f24da35ba05106a9f6a3176ee50d86b2` | `b6b04b67c312135d226aaaf91600ceb5f661fab35a8e237e897f366847a272aa` |
| `🏃️process/🕸️wasm/🔣️policy/🟦️.ts` | `d97835b9c09040a0bce21db310e00767864d86fecb14b992856f6cd8a4a36f77` | `b82e78c298f07b4272f448167a6d66067c366462e7ff48ebb3a0d830b72318dd` | `dea5b1c346ee97b92891068cb0a5c0f4f09d1ba4ec9e3f1aaf5f96125ba86d27` |

`np-reconciliation.ts` checks the exact historical base, accepted postimage, current live bytes and unique peer delta, reverses that delta to prove the accepted bytes survive, and checks the staged output. Its write run `20261229T150905711Z-20008-hx9rco` and separate read-only run `20261229T150910631Z-20318-p37je7` passed. Independent Git three-way `merge-file -p` returned zero and produced byte-identical results for both owners in `20261229T151001514Z-27355-9qytt6`. An earlier exploratory comparison incorrectly stripped the first and last lines of the nested command output; the later comparison used its complete stdout.

No compiler, native test, managed stage gate or live landing was run for these bytes. Neither mu/mf nor historical pin or test receipts was changed. The stage must not be treated as a complete release source cut or published independently of its required owning changes.

## Proposed successor custody

After the active preparation batch terminates, a new composer should require its exact terminal receipt and retain the existing checks for nn, mp and r. It should verify the immutable np manifest and postimages above, recheck both live bases, and explicitly substitute the two np postimages for the corresponding mu/mf paths. It must reconcile the nn Pages postimage with the accepted mk behavior by review and tests rather than reverting nn or declaring the old mk hash current. All other accepted source paths and deletion checks remain exact.

The successor must obtain new combined managed-gate, cancellation, editor and lock receipts for the exact reconciled source and approved dependency locks. A new source landing must bind those run IDs and preserve the terminal preparation batch result. Only after that landing can a new descriptor and full checkout be captured; the later component provenance and pin evidence must identify the newly tested context bytes. The existing native-site observer, export and full-editor acceptance must consume the new descriptor and receipts. These are proposed changes to the successor scripts and evidence, not edits to the existing relay scripts or historical pins.
