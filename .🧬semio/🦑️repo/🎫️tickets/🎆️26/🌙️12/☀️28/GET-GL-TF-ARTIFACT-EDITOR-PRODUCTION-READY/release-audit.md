# glTF release audit

- The standalone development variant is `stdio-gltf`, with app `s.stdio.gltf@2.0/*#editor`, declared in `✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧬️schema/🔣️.json`. Its release and prototype selection substitute the glTF owner and mesh prototype component crates, tested in `🧪️tests/🧪️component-selection/🟦️.ts`.
- The static Pages publisher is `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🏃️execution/🟦️.ts`. Its interface is `static-site <site> <built distribution> <checkout> [--dry-run]`; it packs, verifies required files, creates a receipt, and never invokes git.
- The site registry `.../🌐️static-site/🎛️sites/🔣️.json` defines cad, forms, raster, flow and shooting only; glTF has no site entry, host, required release files, or site-specific publication validation. The separate `/Users/ueli/Documents/gltf.semio-tech.com` checkout currently contains only `.git` and `README.md`.
- Vite release output and component selection are configured in `.../🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts`. The release test coverage currently checks declaration, routing, component substitution, and prepared boot catalog; it does not demonstrate a built glTF release loading from Pages or editing and saving a file.
- Focused tests: `repo test-file '✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧪️tests/🚪️route/🟦️.ts' '✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧪️tests/🧪️component-selection/🟦️.ts' '✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧪️tests/🪟️boot-catalog/🟦️.ts' --language=en`.
- `repo release` compiles release components globally; it is not a site-specific distribution command. The exact site build invocation remains unverified.

## Pages smoke review

`pages-smoke.ts --built` verifies required inputs and packs a temporary site, but does not invoke `publishStaticSite`: it does not cover publication admission, HTML rewriting, receipt, checkout installation or installed bytes. Direct checkout mode checks release ID shape only, not receipt digests or identity with the current build. HTTP 4xx/5xx are tracked, but transport-level `requestfailed` events are not. Deep-link recovery and offline reload are not exercised. The smoke does exercise opening, editing, export and animation using independent glTF validators. Run the publisher dry-run and smoke the installed checkout when available.
