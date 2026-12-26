"""📇️ Installs the state-part contract law (list, guest half in the render crate, gateway half in the channel frames): apply.py <tree>."""
import pathlib, sys

root = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules"
here = pathlib.Path(__file__).parent
instance, frames = root / "🔌️plugin/🧵️instance", root / "🌉️mcp/🏠️workspace/🧩️artifact-app-frames"
render = instance / "🖼️render"
for path, content in ((instance / "🧫️fixtures/📇️state-parts/🔣️.json", "parts.json"), (render / "🧪️tests/📇️state-parts/🦀️.rs", "guest.rs"), (frames / "🧪️tests/📇️state-parts/🦀️.rs", "gateway.rs")):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text((here / content).read_text())
for library in (render / "🦀️.rs", frames / "🦀️.rs"):
    text = library.read_text()
    mount = '#[cfg(test)]\n#[path = "🧪️tests/📇️state-parts/🦀️.rs"]\nmod state_parts_laws;\n'
    if mount not in text:
        library.write_text(text.rstrip("\n") + "\n\n" + mount)
print("installed")
