from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
catalog = stage / "store-shared-string-catalog"
out = stage / "store-prior-shared-proof-mismatch"
out.mkdir(parents=True, exist_ok=True)
source = (catalog / "verify.py").read_text().split("with TemporaryDirectory", 1)[0]
sys.argv = [str(catalog / "verify.py"), "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"]
scope = {"__file__": str(catalog / "verify.py")}
exec(source, scope)
law = (out / "law.rs").read_text().replace("/*CASES*/", str(ticket / "prior-shared-index-cases.tsv"))
(out / "fixture.rs").write_text(scope["model"] + "\n" + law)
