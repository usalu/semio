"""🐹 Check portable replacement cases with the registered Go modfile reader."""
from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🧪️tests/🔗️replacements/🔣️.json")
cases = json.loads(fixture.read_text())["cases"]
declarations = [case["declaration"].replace("example.test/dependency", f"example.test/dep{index}")
                for index, case in enumerate(cases)]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="go-mod-reader-", dir=generated) as work:
    manifest = Path(work).resolve() / "go.mod"
    manifest.write_text("module example.test/subject\n\n" + "\n".join(declarations) + "\n", encoding="utf-8")
    ran = subprocess.run(
        ["repo", "tools", "exec", "--light", "go", "--", "mod", "edit", "-json", str(manifest)],
        check=True, capture_output=True, text=True, timeout=300,
        env={**os.environ, "GOWORK": "off", "GOTOOLCHAIN": "local"},
    )
    document = json.JSONDecoder().raw_decode(ran.stdout[ran.stdout.index("{"):])[0]
    observed = {item["Old"]["Path"]: item["New"]["Path"] for item in document["Replace"] if not item["New"].get("Version")}
    expected = {f"example.test/dep{index}": case["local"] for index, case in enumerate(cases) if case["local"] is not None}
    assert observed == expected, (observed, expected)
    print(f"Go modfile reader verified {len(expected)} local paths and {len(cases) - len(expected)} exclusions.")
