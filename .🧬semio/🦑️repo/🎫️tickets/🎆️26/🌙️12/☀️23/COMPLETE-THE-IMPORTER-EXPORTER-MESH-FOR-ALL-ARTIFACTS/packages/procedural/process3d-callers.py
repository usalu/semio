"""One-shot update of the process3d test callers to the snapshot-based exchange signature."""
import pathlib, re

root = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d")
TO = "semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot"
for path in root.rglob("*.rs"):
    if "🚪️io" in path.parts or "target" in path.parts:
        continue
    text = path.read_text()
    if "export_process3d_model" not in text and "import_process3d_model" not in text:
        continue
    new = re.sub(r"export_process3d_model\(&(scene|source),", lambda m: f"export_process3d_model(&{TO}(&{m[1]}, Default::default()),", text)
    new = re.sub(r'(import_process3d_model\((?:"[^"]*"|name), &(?:url|base64_data_url\([^()]*(?:\([^()]*\))?[^()]*\)|document_data_url\(bytes\))\))((?:\.expect\("[^"]*"\)|\.unwrap_or_else\(\|error\| panic!\("[^\n]*?\)\)))', r"\1\2.snapshot", new)
    if new != text:
        path.write_text(new)
        print(path.relative_to(root))
