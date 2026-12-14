# IFC Annotation Note and Tag Source Proofs

The warm writer emits dimensions, tags, notes, then leaders. A nonempty note has one literal at its authored position and rotation; style height determines its extent, using Unicode scalar count times height times 0.55. A tag position is the referenced element point plus its offset, with zero rotation. Empty or unresolved annotation layouts have no plan text. The root is still written with no representation.

The House fixture has four tags: an opening size resolved through the opening override/type rule, a bounded-space number, a wall name, and a wall type name. Their literal directions reuse the existing graph direction. The note root follows those tags. Its source is not tied to fixture coordinates.

Private staged donors, all rustfmt-parsed and not compiled or executed:

- `🗑️generated/ifc-original-note-text.rs`: `1b4b6cae51ea7146229b841731075e409b2a17c23078e879f0218051887d96a9`.
- `🗑️generated/ifc-original-note-text-adapter.rs`: `9c2de5a1457ba2c0b50de8539f390bb999cbeb573a43e5ab89047e82e582b3da`.
- `🗑️generated/ifc-annotation-text-generic.rs`: `e3226034eaa6a133cd3b31bd4d6a87d2d6c83019437e2935be3ddcff3ace35b5`.
- `🗑️generated/ifc-original-tag-text.rs`: `c7ad820b5604f7c90edbed91605fd9803572c09c9a2aff7431ad80eb195ad084`.
- `🗑️generated/ifc-original-tag-text-adapter.rs`: `6ed57effd1bdf250bcb0f1fa4671216ca80c9634e32fed04ad26eeed0557d066`.

The tag owner covers wall Name and Type, bounded-space Number, and opening Size. Other target and category families return an explicit unsupported error; generic location and arbitrary explicit outlines require separately paid reference proofs. The size formatter accepts nonnegative scaled values up to one billion and precision up to nine. The generic text writer requires the source-ordered annotation predecessor and generalized root interface described by the parent implementation. All staged files need compilation, fixture assertions, and independently checked IFC output before use.

The language-independent `annotation-house-source-oracle.js` validates source-derived label, position and extent against captured House IFC for all four tags and the note; run `20261213T053505456Z-23841-hvpz0a` passed. This checks the warm fixture and the intended formulas, not the staged Rust implementation.
