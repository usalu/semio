# Clipboard Workspace Resolution

The failed staged command selected `semio-s-artifact-draw-drawing-editor-interaction-tests` from the checkout-root Cargo workspace. That package exists, but is a member of `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml`, not the root workspace. The companion manifest names that exact package; its `🦀️.rs` mounts the clipboard test as `clipboard::tests`. The held regression is added by `clipboard-compact-roundtrip.guarded.mjs`, not present in the live test file.

`stageCargoArgumentsV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts` defaults to the overlay root manifest when no `--manifest-path` is provided and resolves a relative manifest path against the overlay. From the repository root, the corrected focused staged invocation is:

```sh
repo --language=en stage cargo '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/cb' --store=shared --configuration=prototype -- test --offline --locked --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml' -p semio-s-artifact-draw-drawing-editor-interaction-tests --lib clipboard::tests::compact_clipboard_native_roundtrip_keeps_the_same_document_blob -- --exact
```

This is source-based command resolution, not a successful rerun. The earlier stage log reports exit 101 after waiting for capacity and says the package ID did not match; it establishes no compile or runtime outcome. The staged regression and its dependencies must still be checked in the actual stage before using the command as evidence.
