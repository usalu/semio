# ISO 16757 manufacturer authoring

The Catalogue hierarchy renders manufacturer ID and preferred name in English and German. The editable surface binds them to `catalogue.manufacturer.id` and `catalogue.manufacturer.names.preferred.text`; the view surface shows the same values without commands. Preferred name uses the existing rename event. The ID has a typed change event, sparse diff application and inversion, edit rule, aggregate and payload schemas and TypeScript readers, and text and binary codecs. The SQLite snapshot already persists manufacturer ID and names.

The language-agnostic change-ID fixture is registered in the ISO mutation feature and the independent Python vocabulary. Rust mutation coverage checks forward and inverse, and editor coverage checks both fields through `setField`. The ticket's `iso16757-manufacturer-witness.mjs` passed using Node's type stripping: the actual TypeScript operation and diff readers round-tripped the fixture, Ajv validated the payload schema, and an independent application matched the after snapshot.

The repo TypeScript check did not complete and was cancelled. Rust and editor integration tests have not run, and the Python feature witness has not been executed. Generated schema catalogs and other repository-wide derived registries may need regeneration and verification. These results do not establish browser-level behavior or end-to-end replay.

The catalogue mutation, aggregate, text and binary crates already declare the required catalogue, model and diff dependencies. No Rust manifest dependency was added. ISO SQLite contains a snapshot projection, not separate mutation or diff projections, and was not changed; SQL archive replay remains unverified.
