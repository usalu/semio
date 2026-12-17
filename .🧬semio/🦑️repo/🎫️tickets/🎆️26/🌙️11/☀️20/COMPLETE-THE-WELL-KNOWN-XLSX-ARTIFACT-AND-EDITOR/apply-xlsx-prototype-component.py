from pathlib import Path

root = Path("🌎️hub")
member = "🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️xlsx-prototype/📦️packages/🦀️rust"
manifest = root / member / "Cargo.toml"
workspace = root / "Cargo.toml"
text = workspace.read_text()
line = f'    "{member}",\n'
if line in text or manifest.exists():
    raise SystemExit("prototype component already exists")
anchor = '    "🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/📦️packages/🦀️rust",\n'
if text.count(anchor) != 1:
    raise SystemExit("office workspace anchor changed")
manifest.parent.mkdir(parents=True, exist_ok=True)
manifest.write_text('''[package]
workspace = "../../../../../../.."
name = "semio-hub-stdio-office-xlsx-prototype-component"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Prototype-only XLSX composition for Stdio Office"

[lints]
workspace = true

[package.metadata.component]
package = "semio:stdio-office"

[package.metadata.semio]
role = "hub"

[lib]
crate-type = ["cdylib"]
path = "../../🦀️.rs"

[dependencies]
semio-framework = { workspace = true }
semio-framework-pack = { path = "../../../../../../../../🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust" }
semio-hub-stdio-xlsx-apps = { path = "../../../../../🗃️apps/📊️xlsx/📦️packages/🦀️rust" }
semio-hub-stdio-xlsx-registration = { path = "../../../../../🗃️apps/📊️xlsx/🪪️registration/📦️packages/🦀️rust" }
semio-plugin = { workspace = true }
semio-s-artifact-stdio-contract = { workspace = true }
semio-s-artifact-stdio-xlsx = { workspace = true }
''')
workspace.write_text(text.replace(anchor, anchor + line, 1))
