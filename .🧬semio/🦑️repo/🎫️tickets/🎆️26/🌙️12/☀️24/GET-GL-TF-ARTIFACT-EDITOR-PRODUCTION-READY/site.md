# 🚢️ Site lane

Commands, order and durations: `🚢️static-site/README.md`.

## Changed

- New variant `✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf` and `devContribution` on the `stdio-gltf` playground row (mesh component `Cargo.toml`).
- Distribution modules take the site from `🪪️site/🔣️.json` (`SEMIO_RELEASE_VARIANT`, `draw` when unset): texts, link preview, own 404 page, published README.
- Static glTF build hides the sync tab through `VITE_S_SYNC_TAB=hidden` (`release.vite.config.ts` only); draw is unaffected.
- `.claude/launch.json`: `stdio-gltf-react` (6251).
- `visit.mjs` walks the real windows, commands, labels and examples; `scan.mjs` stops above 95 MB, warns above 50 MB.

## Open

- No component build exists yet, so no walk has run against the real editor. The roles and names in `visit.mjs` come from the sources and are unproven: tree item and field names, `Escape` to deselect, the save buttons after deselecting, `ControlOrMeta+o`.
- The `files` journey needs the generated acceptance file `textured-10mb.glb`.
- Sizes of the real component are unmeasured. Firefox and Safari are untested.
- The variant route test stops at `Unknown runtime component stdio-mesh` until the descriptors are regenerated.
