# Primitive Hashing and Linked Editing

Implements `✏️s/🔌️plugins/📐️cad/AGENTS.md` (`## Primitive`, `## ModelSpace`).

## Design

- **Hash = derived read side.** A primitive hash is recomputed from the geometry on demand, never stored. Mutations stay events (`translatePrimitive`), hashes follow.
- **Merkle content hash.** vertex = position; edge = curve scalars + ordered vertex hashes; wire = ordered edge hashes; face = surface scalars + ordered wire hashes; shell/solid = sorted child hashes. Ids and attributes are never inputs, so equal primitives hash equally across models (a shape box face and the energy wall that references it).
- **Digest.** 128-bit FNV-1a over `kind|payload`, 32 hex digits. Scalars are quantized to integer nanounits (`floor(v*1e9+0.5)`), so there is no float formatting in the payload and Rust, TypeScript and Python agree bit for bit.
- **Linked edit.** `apply_linked_edit(models, origin, TranslatePrimitive{id, delta})`: look up the primitive's kind+hash in the origin; in every model translate the vertices of every primitive with that kind+hash; refit planar faces that touched moved vertices (centroid origin, Newell normal, sign kept); recompute hashes.
- **Unlink warning.** A model that shared at least one hash with the origin gets a `cad.link.models-unlinked` warning when (a) it has no equal-hash counterpart of the edited primitive, or (b) a primitive of it changed that has no counterpart in the origin (a foreign primitive reached by the edit), or (c) equal-hash primitives diverged. Models sharing nothing are never warned.
- **Transfer.** `transfer_primitives(source, faceIds, prefix)` copies faces with their subtree under prefixed ids (scalars untouched, hashes identical): the primitive side of `spatial.shape -> aec.building.energy` (walls, roof, base plate reference the box faces).
- **i18n.** Notice `cad.link.models-unlinked` in en + de, Rust table `✏️editor/📣️fault-notices` and TS `modelsUnlinkedNotice` (`{en,de}` label).

## Files

Rust (authoritative):
- `…/✳️any/🧬️schema/💡️inferences/#️⃣primitive-hash/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`)
- `…/✳️any/🧬️schema/💡️inferences/🔗️linked-edit/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`)
- `…/✳️any/🧬️schema/💡️inferences/🦀️.rs` (mounts both modules)
- `…/✳️any/✏️editor/📣️fault-notices/🦀️.rs` (en/de notice)

TypeScript mirror:
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🟦️.ts` (Merkle hash functions, `fnv1a128Hex`, `primitiveTicks`; replaces the id-based 32-bit hashes)
- `…/📐️geometry/🧊️model/🟦️.ts` (`hashModelPrimitives` bottom-up)
- `…/📐️geometry/🔗️linked-edit/🟦️.ts` (new) with barrel `📦️packages/🟦️typescript/📐️geometry/🔗️linked-edit/🟦️.ts` and `package.json` export
- barrel re-exports renamed in `📦️packages/🟦️typescript/📐️geometry/🟦️.ts` and the cad `🫀️kernel` barrels
- existing hash test adapted: `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/📐️geometry/🧪️tests/🧪️semio-tech-cad-js-core-vec/🔁️model-space-and-transformations/🟦️.ts`

Language-agnostic test data (schema first): `…/✳️any/🧪️tests/🧫️fixtures/🔗️linked-editing/📋️schema.json` and `🔣️.json` (box, transfer to energy, four cases, hash vectors), TS test `…/✳️any/🧪️tests/🔗️linked-editing/🟦️.test.ts`.

## Cases (fixture)

1. Move the vertical edge `ev1` in the shape: south and east walls, roof and base plate move in the energy model, north and west stay, no warning, all transferred faces keep equal hashes.
2. Same from the energy model: the shape follows.
3. Edit an energy-only window edge: shape cannot follow, warning for `shape`.
4. Energy has a foreign face sharing a moved vertex: warning for `energy` listing the changed foreign primitives.

## Verification

- Third-party/independent validation: published FNV-1a 128-bit vectors (`""`, `a`, `foobar`) asserted in Rust and TS; fixture `hashVectors` were produced by an independent Python implementation (`scratchpad/vec.py` logic) and are asserted in Rust and TS.

## Results

See bottom section, filled after the runs.
