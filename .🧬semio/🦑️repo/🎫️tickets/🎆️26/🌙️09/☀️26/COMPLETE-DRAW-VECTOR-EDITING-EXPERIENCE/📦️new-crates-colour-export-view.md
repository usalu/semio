# 📦️ New crates of the session "Draw: colour, export, view"

For the main session, which adds the members and regenerates the lock. Nothing here is compiled. The list is **not complete yet**: PDF import, EPS and the batch file helper add none. The view modules add none; they give `semio-ui-styling` a test dependency on `serde_json`.

| Crate | Path | Consumers in phase B | State |
| --- | --- | --- | --- |
| `semio-ui-contract-colour` | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/📦️packages/🦀️rust` | wgpu UI target (colour picker), draw model or editor | manifest written |
| `semio-framework-pixels-pages` | `🧰️framework/🔨️modules/🔲️pixels/📄️pages/📦️packages/🦀️rust` | `semio-framework-pixels` (re-exported as `pages`), `semio-framework-pixels-gif-encoding`; no dependencies | manifest written |
| `semio-framework-pixels-gif-encoding` | `🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/📦️packages/🦀️rust` | `semio-framework-pixels` (re-exported as `gif_encoding`), stdio crate of `🎞️gif/…/9️⃣89a/…/🧬️schema` | manifest written |

New edges between existing crates (they change the lock too): `semio-framework-pixels` to `semio-framework-pixels-vp8l`, and for its tests to `semio-framework-pixels-vp8l-job`. The gif crate uses `semio-framework-pixels-gif` and `semio-framework-value` for its tests only. Exact lines: `🗜️raster-encoders.md`, edit plan 0, 2 and 6.

From the export route (`📤️plan-export-route.md`): draw's `editor-io-commands` crate and the layout plugin's `🚪️io` crate each get `semio-framework-deflate`, because stdio's stored ZIP stream moves into it.

From PDF import (`📥️pdf-import.md`, section 1): draw's read crate gets `semio-s-artifact-stdio-pdf` and `semio-ui-locale`; `editor-io-commands` gets `semio-s-artifact-stdio-pdf` and `semio-framework-hash`. From the colour picker: the wgpu layout crate gets `semio-ui-contract-colour`.

Beside its `Cargo.toml` the colour crate has a `📋️project.json`, so the project lists that name every project (for example `📋️build-owners.json`) need its row too. Not checked how those are produced.
