# Milling Machine Face Mill Typed Archive

The staged archive composes over Spray with measure/recipe tags 61/64 and SQLite tables 149/150. The operation has fifteen installed numeric settings, eleven authored finite world-coordinate triples (datum, table, support, low/high jaws and spindle travel), and three strict boolean witnesses. The recipe binds fifteen installed parameter identifiers. No free pose or inferred support is serialized.

The catalogue preserves original cutter, depth and table values; additional dimensions, feeds and spindle settings are explicitly labeled assumed. Generic edge-distance rules are removed because the cutter must overtravel the face; the physical planner checks cutter/arbor travel, collisions, support and clamping. The stock-size messages avoid claiming secure clamping. Initial production material is certified MildSteel only; Aluminum remains an independent neutral geometry case because it is not yet a Process3D stock material.

A physical SQLite exporter/importer round-trip passed 209 assertions for 48 exact binary64 words, signed coordinates, three strict boolean columns, table widths, foreign keys and pose refusal. JSON Schema, GraphQL, protobuf and TypeScript checks passed. Packed catalogue parity, all 15 binding units, absence of the two edge rules, and complete dispatch census (64 recipes, 60 measures) were checked. Native binary/text SQLite and Flow laws are staged and rustfmt-parsed but not compiled or run.

Exact certified retained-box geometry, per-revision replay, material provenance, native compilation, editor placement/preview, localized presentation and App acceptance remain pending before mounting. No production files were changed.
