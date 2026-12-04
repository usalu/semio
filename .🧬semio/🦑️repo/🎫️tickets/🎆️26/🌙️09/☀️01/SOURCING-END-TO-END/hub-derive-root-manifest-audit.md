# Hub Derive Root Manifest Audit

Read completed 2026-12-04T19:21:08.600670+01:00. Live filesystem scan; files may change concurrently. No builds or production edits.

Parsed all 292 Cargo.toml files under 🌎️hub (including the workspace root and retained nested source). The workspace declares 290 member paths; 0 member manifests are missing; 0 TOML parse failures.

Found 26 missing path dependency declarations in 26 manifests; 26 are workspace members. Grouped by dependency name and resolved target:
- 26 × `semio-framework-value-derive-root` → `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/🧭️derive-root/📦️packages/🦀️rust/Cargo.toml`.

Affected workspace manifests:

- `🌎️hub/🧩️compositions/🎥️shooting/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🎪️demonstrator/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/💡️reasoning/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/📖️playbook/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🖨️raster/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/🏗️projection/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/4️⃣1.4/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/👁️viewers/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/⚙️engine/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/🎮️commands/🖼️media/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/🎮️commands/🛠️authoring/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/🧱️foundation/📦️packages/🦀️rust/Cargo.toml`
- `🌎️hub/🧩️compositions/🪵️sourcing/📦️packages/🦀️rust/Cargo.toml`

The path scan walks normal, development, build, target-specific, workspace, patch, and replace dependency tables as present in these Hub manifests. It checks Cargo.toml existence, not package-name consistency, transitive external manifests, Cargo metadata, compilation, or lockfile correctness.

Ownership signal: the existing [derive-root probe](derive-root-probe.md) identifies peer-owned F2ab and its separate landing chain; its staged files were unavailable on this machine when that probe was recorded. The current task assignment identifies a sibling agent addressing the missing manifest. These signals do not establish that the migration has landed.
