from pathlib import Path
import json
import sys
import tomllib

scope = Path(sys.argv[1])
artifact = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
contract = json.loads((artifact / "📜️artifact-definition.json").read_text())
composition = json.loads((artifact / "🧩️composition/🔣️.json").read_text())
office = json.loads((scope.parent / "🧩️component/🔣️.json").read_text())
package = tomllib.loads((scope / "📦️packages/🦀️rust/Cargo.toml").read_text())["package"]["metadata"]
host = composition["runtimeHost"]
codec, = [entry["native_factory"] for entry in contract["codecs"]
          if entry.get("native_factory", {}).get("factory_id") == "stdio.native.xlsx.v1"]
kind = codec["artifact_kind"]
schema = codec["artifact_schema"]
owner, = package["semio"]["depends-on"]
assert any(row == {"id": kind, "schema": schema, "owner": owner}
           for row in office["manifest"]["hostedArtifactKinds"])
assert package["component"]["package"] == office["packageId"] == f"semio:{host}"
rows = [f"plugin {host}", f"host {kind} {schema} {owner}", f"kind {kind}",
        f"topic stdio.artifact-catalog.{host}"]
rows.extend(f"app {row['id']}" for row in office["manifest"]["apps"]
            if row["dialect"]["artifactKind"] == kind)
assert len(rows) == 4 + len(composition["apps"])
assert sorted(rows) == (scope / "🧪️tests/contract.txt").read_text().splitlines()
print(f"{len(rows)} scoped component declarations agree")
