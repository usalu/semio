# IFC4 Roof and Ceiling Authoring

The warm House sequence has roof groups #5359–5365 followed by the sloped ceiling group #5366–5368. The roof source order is 0 then 1; the authored ceiling is ordinal 3. The Bay thermal derivation uses original room 10 minus room 0, upper-storey and sole-upper proofs, an interior point and the actual roof sample. The Main roof has an authored thermal override.

Three private source stages were verified together on canonical 2035, SHA-256 `96f78ce31ae0415a4c6055915eab267617079c792392852f99d36806611d37ba`, native source verifier run `20261213T204013824Z-82244-ovit54`:

- `bim-editor-roof-ceiling-authoring-run-2033-delta` SHA-256 `d20f1fb33ee82a8452cae46ee923b69ee4f5ad5a8165254ac5275618575454b3`: two typed roof rows and one typed ceiling, with snapshot and operation scope, resumable preparation and selected retirement.
- `bim-editor-roof-energy-proof-2035-delta` SHA-256 `e9b7498fd836261fce285263172bacc666a7a4bf42bff1b4c0d095fdc1cdddc6`: exact source-bound upper-storey, difference, interior sample and roof witness.
- `bim-editor-roof-authoring-publication-2035-delta` SHA-256 `3331cb5bb64e16224c0cccbff62fa29c63102dcf5af3d4f91b0b751c350f826b`: owns original curved-room proofs 10 and 0, the energy proof and authoring run; borrows actual slab, roof and ceiling occurrence receipts, and exposes the final ceiling receipt.

The verifier parsed the three staged Rust files and checked the overlay; it does not typecheck or exercise their funded turns. They require module declarations and an integrated funded House fixture before their production route is established. No Cargo or live source writes were performed.
