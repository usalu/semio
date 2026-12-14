# Annotation Text Donor Research

The ticket-local generated donors provide incremental assembly of IFC direction, two-dimensional placement, planar extent and text literal rows, plus a bounded two-dimensional direction-reuse scan. They are isolated building blocks, not a completed export path.

- `🗑️generated/ifc-dimension-text-row-donor.rs`: SHA-256 `4f5a43850be4976dd0696eac683d0b49e27f5c7159e6ad38f55e3e6894c5604e`.
- `🗑️generated/ifc-dimension-text-direction-scan.rs`: SHA-256 `91ea5901d542d93d168903c695d253e34faab58fdb898145af50103bc5f583e3`.

Both pass rustfmt parsing. Neither was built or tested. Completion requires source and predecessor authentication, incremental point admission, source stability verification, ordered reservation and append, integration, and tests asserting first and second literal numbering and direction reuse. The source text proof limits precision to nine and scaled magnitude to one billion.

A preliminary graph builder was subsequently staged as `🗑️generated/ifc-original-dimension-text.rs`, SHA-256 `50348c52a2ffd2d321ad526d98e02a48c9e41ee4fe4bbabdf9af482ad62c4e25`. It uses line or prior text receipts and reuses a matching paid 2D direction scan, but has only been parsed by rustfmt. It needs mounting, concrete proof adapter, test coverage, and review of same-length source-label changes before use.
