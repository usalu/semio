"""🧬 Check the Result-returning data URI encoder is mapped to the package finding."""
from pathlib import Path
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io")
provider = (root / "🦀️.rs").read_text()
consumer = (root / "🎬️scene-assembly/📦️package/🦀️.rs").read_text()
assert "pub fn try_encode_data_uri(media_type: &str, bytes: &[u8]) -> Result<String, semio_framework_value::ValueError>" in provider
assert "try_encode_data_uri(mime, bytes).map_err(|_| too_large(&path))?" in consumer
print("glTF Result error maps to the package finding")
