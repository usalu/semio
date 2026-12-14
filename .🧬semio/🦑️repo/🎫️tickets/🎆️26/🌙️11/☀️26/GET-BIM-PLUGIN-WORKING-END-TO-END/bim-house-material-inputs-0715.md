# House IFC4 Material Inputs and Publication

December 13, 2026, 07:15 UTC

## Staged source

The House fixture now requests the graph-bound inputs for the 77 bindings expected from the historical material relationships. The coverage includes 13 type-to-layer-set bindings, 30 wall usages, four slab usages, four ceiling usages, four frame type and occurrence bindings, eight roof layers, six railing parts, seven wall sweeps, and the ramp. The stair stringers have explicit presence-or-absence proofs, with absence expected for the two House stringers. The fixture assertions and integration source parsed with rustfmt. The complete Rust fixture still needs an admitted run.

The writer now has a bounded stable merge for material definitions, with original registration order preserved within each definition. The separate publication cursor uses the first related object's authored or generated key and checks every reference against the retained group before advancing to the next row. It requires a distinct complete-inventory owner. The staged capture has individual inputs and the publication cursor, but still needs the source-coverage assembly that mints the complete owner and wires publication after type row #4168. The next acceptance target is all 58 material relationship rows #4169–4226.

## Verification

- The exact merge method and ordering check passed 788 isolated Rust cases with denied work, denied mutation, cancellation, resumption and a stable standard-library ordering oracle in run `20261213T070939588Z-43607-ai4h3b`. This used a local admission test double and did not compile the BIM workspace. The temporary executable was removed.
- Two historical IFC4 captures agree on the 58 material relationships. Independent IfcOpenShell checks confirmed all 38 layer usages, the frame order in #4173 and the sweep order in #4175. The historical #4170 GUID matches hashing the generated key `#1971`. Its graph tag `rf-bay:layer1` gives a different GUID. [Material relationship census](house-material-relationship-frontier.md) · [Material input research](material-input-research.md)
- Exact source verification accepted 69 ordered deltas, 130 changed paths and 411 composed paths. Run `20261213T071529998Z-44851-7twlo0`. The updated [private source index](🗑️generated/bim-canonical-0715.json) has SHA-256 `b9f36c2139e0009d00f765becb7c9aa2e5dd773c57405185426e230d9dff30ca`. The same three live preimages differ, covering the Cargo lockfile and two OS inference files. The read-only holder for the retained cuts was alive at 07:15 UTC. The shared checkout was left untouched.

## Remaining work

Assemble the bindings in warm registration order and certify one-to-one coverage against the authored and graph-issued inventories. Only then transfer the complete owner and assert the emitted relationship IDs, GUIDs and ordered memberships. In particular, register the column and beam type bindings before their physical occurrences, preserve child-before-parent railing registration, and authenticate cases that contribute no relationship. The current House sweep cohort begins at run zero. General generated suffix handling belongs in the complete coverage path if the first issued run starts later.

The local sampler still fails on the missing `hostAvailableOrFreeBytesV1` export, including when previewing collection for g1-m11. The fleet read found zero ready or idle workers. g1-m11 remained in repo-mcp setup after 40 failed attempts in the recent window and showed 4.44 GiB free. The local free space remained about 3.4 GiB against 13.5 GiB required. No workspace compiler or runtime run was admitted. Hosted and WASM House, all downloads and same-run IFC/BCF, Office, Demo, installed Stdio, WGPU House and the paid production entry point remain open.
