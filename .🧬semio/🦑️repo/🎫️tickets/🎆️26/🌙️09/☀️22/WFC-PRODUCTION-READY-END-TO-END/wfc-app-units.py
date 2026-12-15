from pathlib import Path
import json
import re
import sqlite3
import tomllib

workspace = Path("🌎️hub")
composition = Path("🧩️compositions/🀄️wfc")
package = Path("📦️packages/🦀️rust/Cargo.toml")
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
root = tomllib.loads((workspace / composition / package).read_text())
catalog = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]
source = (workspace / composition / "🗃️apps/🦀️.rs").read_text()
hub = (workspace / composition / "🦀️.rs").read_text()
fleet = tomllib.loads((workspace / composition / "🗃️apps" / package).read_text())
assert root["dependencies"].get("semio-hub-wfc-apps", {}).get("workspace") is True
assert '.declare_artifact(semio_s_artifact_wfc' not in hub
assert ".editor_mutation_roster::<" not in hub and ".viewer_mutation_roster::<" not in hub
with sqlite3.connect(":memory:") as db:
    oracle = db.execute(
        '''
        SELECT 'semio-hub-wfc-' || (variant.value ->> 'name') || '-' || (role.value ->> 'name') || '-app'
        FROM json_each(?, '$.variants') variant CROSS JOIN json_each(?, '$.roles') role ORDER BY 1
        ''',
        (json.dumps(fixture), json.dumps(fixture)),
    ).fetchall()
units = []
for variant in fixture["variants"]:
    for role in fixture["roles"]:
        name = f"semio-hub-wfc-{variant['name']}-{role['name']}-app"
        app = variant["type"] + role["type"]
        path = composition / "🗃️apps" / variant["path"] / role["path"]
        directory = (path / package).parent.as_posix()
        assert fleet["dependencies"].get(name, {}).get("workspace") is True, name
        assert directory in catalog["members"], name
        assert catalog["dependencies"][name]["path"] == directory, name
        manifest = tomllib.loads((workspace / path / package).read_text())
        assert manifest["package"]["name"] == name, name
        assert manifest["dependencies"][variant["dependency"]]["workspace"] is True, name
        implementation = (workspace / path / "🦀️.rs").read_text()
        assert len(re.findall(r"pub enum \w+: PluginApp", implementation)) == 1, name
        assert re.search(rf"\b{role['type']}\({app}App\),", implementation), name
        assert re.search(rf"\b{app}\({app}Apps\),", source), name
        assert re.search(rf"impl From<{app}App> for WfcApps", source), name
        units.append((name,))
assert sorted(units) == oracle and len(units) == 10
for variant in fixture["variants"]:
    name = f"semio-hub-wfc-{variant['name']}-registration"
    path = composition / "🗃️apps" / variant["path"]
    directory = (path / package).parent.as_posix()
    assert root["dependencies"].get(name, {}).get("workspace") is True, name
    assert directory in catalog["members"], name
    assert catalog["dependencies"][name]["path"] == directory, name
    implementation = (workspace / path / "🦀️.rs").read_text()
    assert "pub fn artifact()" in implementation and ".editor_mutation_roster::<" in implementation, name
    assert ".viewer_mutation_roster::<" in implementation, name
print("WFC app compilation units: ten exact owners, workspace registration and SQLite agree.")
