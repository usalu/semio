# Native Tendering Layout publication

`publish_layout` composes editable Layout stories and threaded text frames, embeds validated Tendering JSON and locale, and carries invitation and simplified markers. `embedded_layout_tender` checks the source and invitation marker. The existing Layout reader independently accepted English, German, invitation and mixed-VAT/optional samples and accepted an edited quantity.

The 14 standalone Tendering tests passed offline, including the publication, source roundtrip, marker rejection and long-text pagination test. Run from `/tmp`:

```sh
SEMIO_WORKSPACE_ROOT='/Users/ueli/Documents/semio' RUSTUP_TOOLCHAIN=stable-aarch64-apple-darwin CARGO_HOME='/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home' TENDER_LAYOUT_OUTPUT='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated' CARGO_TARGET_DIR='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/cargo' repo capacity run --memory=512 -- repo tools exec cargo -- test --offline --locked --manifest-path '/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/📦️packages/🦀️rust/Cargo.toml' --lib
```
