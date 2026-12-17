# GIS map viewer text export

The `semio-s-artifact-gis-gismap-gismap` viewer's mirrored crate root omitted the UTF-8 text export module that the shared GIS map IO registry already calls. The canonical artifact root already re-exported the existing `semio_s_artifact_gis_gismap_mutations` provider, and that provider declares the `txt::v_utf_8::any` serializer without a feature gate. The viewer mirror now re-exports that same provider. No serializer, type, or dependency was duplicated.

The frozen `9d8662bce1cb` viewer mirror SHA-256 was `e797e7d478b2b2edb30b099f9f485dce38027d5aeda5feef909740052ac23db4`. The repaired viewer mirror SHA-256 is `3d7b6c18898edc2e303980dc479dca40f10899ac48e515ef94e5ab0568562aac`. The canonical serializer SHA-256 is `ddca1d0459d78154e96301b2ec509f4c89d11bd2c5ababd8caa2c6cd9c010fc9`.

Pinned rustfmt parsed the viewer module tree. The ticket-local neutral fixture passed Ajv schema validation and an independent SQLite comparison of five viewer/root export routes; the oracle also checks the actual provider declaration, UTF-8 serializer, dialect, and a negative missing-text case. These are source-level checks, not a Rust type check. No Hub or native build was started.

On December 17 a fresh-cut readiness scan found the live viewer mirror back at the exact pre-fix SHA-256. I restored the one canonical text re-export. The live mirror again matched `3d7b6c18898edc2e303980dc479dca40f10899ac48e515ef94e5ab0568562aac`. Both Ajv validation and the independent SQLite route oracle passed again. The earlier immutable cut was read for comparison only.
