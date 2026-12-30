"""🔗 Validate the shared Rust policy against the neutral host fixture."""
import json
import subprocess
from pathlib import Path
root = Path.cwd()
here = Path(__file__).parent
fixture = json.loads((root / "🧰️framework/🔨️modules/🖱️ui/🖥️host/🧪️tests/🧫️fixtures/🔗️external-link/🔣️.json").read_text())
source = (root / "🧰️framework/🔨️modules/🖱️ui/🧬️contract/external-link.rs").read_text()
q = lambda x: json.dumps(x, ensure_ascii=False).replace("\\u0000", "\\0")
checks = [f"assert_eq!(is_external_link({q(row['address'])}), {str(row['accepted']).lower()}, {q(row['id'])});" for row in fixture["addresses"]]
out = here / "🗑️generated"
out.mkdir(exist_ok=True)
generated = out / "external-link-shared.rs"
generated.write_text(source + "\nfn main() {\n" + "\n".join(checks) + "\n}")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-o", out / "external-link-shared", generated], check=True)
subprocess.run([out / "external-link-shared"], check=True)
print(f"{len(checks)} shared-policy cases passed")
