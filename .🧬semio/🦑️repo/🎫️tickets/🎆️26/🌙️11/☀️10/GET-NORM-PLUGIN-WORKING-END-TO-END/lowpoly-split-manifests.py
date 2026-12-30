from pathlib import Path
import json

base = Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((base / "🧪️tests/🪞️mirrors/command-splits.json").read_text())
pending = []
for kind, directory in [("media", "📤️media"), ("paint", "🖌️paint")]:
    source = base / "✏️editor/🎮️commands" / directory / "🦀️.rs"
    manifest = source.parent / "📦️packages/🦀️rust/Cargo.toml"
    if not source.is_file() or manifest.exists():
        raise SystemExit(f"source missing or peer manifest already present: {manifest}")
    row = fixture[kind]
    text = '[package]\nworkspace = "../../../../../../../../.."\nname = "' + row["package"] + '"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'
    text += "".join(name + " = { workspace = true }\n" for name in row["normal"])
    if row["dev"]:
        text += "\n[dev-dependencies]\n" + "".join(name + " = { workspace = true }\n" for name in row["dev"])
    pending.append((manifest, text))
for manifest, text in pending:
    manifest.parent.mkdir(parents=True, exist_ok=True)
    with manifest.open("x") as output:
        output.write(text)
    print(manifest)
