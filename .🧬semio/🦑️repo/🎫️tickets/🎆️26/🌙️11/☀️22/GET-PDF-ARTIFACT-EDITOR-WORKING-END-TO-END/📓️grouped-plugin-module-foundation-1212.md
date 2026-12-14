# Grouped Plugin Module Foundation

The existing trusted bootstrap plugin module is singleton: its manifest and component receipt identify one compiled component. The separate grouped module schema records the held source cut, merged descriptor digest, and the ordered factory component, source and transpile receipt digests and core paths. It describes content-addressed files with SHA-256, BLAKE3 and byte length. It is not wired into publication or the existing singleton loader.

The prototype grouped publication verifies retained models and byte receipts, component and source receipt identities, transpile receipt and core digests, and combines canonical descriptor pairs before creating the per-factory bridge. A future release producer must perform equivalent checks under the held source and artifact authority, compute the file facts from stable bytes, and then invoke the projection. The projection itself is data validation and confers no authority or physical byte verification. A separate loader contract is required before publication.

The focused fixture validates schema independently with AJV and receipt membership with SQLite. It tests ordered exact factory identities, missing or altered receipts and cores, wrong source cut or descriptor, path and roster collisions, and a Cargo package containing an underscore. Red run 20261212T104009231Z-9189-9kqxnf exposed the underscore restriction; green run 20261212T104025033Z-9634-2akpqt passed 20 assertions.

Files: grouped-module/🟦️.ts, grouped-module/🧬️schema/🔣️.json, grouped-module/🧪️tests/🔣️.json, grouped-module/🧪️tests/🟦️.test.ts under 🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle.
