import hashlib
import json
from pathlib import Path

root = Path.cwd()
hub = root / "🌎️hub/🧩️compositions/🗄️stdio"
stages = root / ".cache/b/r/m/components/stages/describe"

def descriptor(path):
    digest = hashlib.sha256(path.read_bytes()).digest()
    matches = [p for p in stages.glob("*/🛂️.descriptor.semio") if hashlib.sha256(p.read_bytes()).digest() == digest]
    assert matches
    decoded = [json.loads((p.parent / "🔣️.json").read_text()) for p in matches]
    assert all(value == decoded[0] for value in decoded)
    return decoded[0]

text = descriptor(hub / "🧩️extensions/🔤️text/🧩️component/🛂️.descriptor.semio")
core = descriptor(hub / "🧩️component/🛂️.descriptor.semio")
rows = json.loads((hub / "🧩️composition/🧪️tests/🪪️owner-pairs/🔣️.json").read_text())["rows"]
rows = [row for row in rows if row["owner"] == "stdio-text"]
artifacts = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"
recipes = [json.loads((artifacts / name / "🧩️composition/🔣️.json").read_text()) for name in ("🔤️txt", "📰️xml", "🧾️json", "📊️csv", "📑️tsv", "🌐️html")]
playgrounds = [item for recipe in recipes for item in recipe["playgrounds"]]
assert len(playgrounds) == 8 and all(item["owner"] == "stdio-text" and item["app"].endswith("#editor") for item in playgrounds)
expected = {(item["app"].removesuffix("#editor") + "#" + role, role) for item in playgrounds for role in ("editor", "viewer")}
actual = [(app["id"], app["role"]) for app in text["manifest"]["apps"]]
assert len(expected) == len(actual) == 16 and set(actual) == expected
for row in rows:
    recipe = json.loads((root / row["contribution"]).read_text())
    for role in row["roles"]:
        assert any(all(app[k] == role[k] for k in ("role", "variant", "type", "factory")) and app["owner"] == "stdio-text" for app in recipe["apps"])
    assert row["playground"] in recipe["playgrounds"]
for recipe in recipes:
    assert len(recipe["apps"]) == 2 * len(recipe["playgrounds"])
    assert all(app["owner"] == "stdio-text" for app in recipe["apps"])
kinds = {("s.stdio." + recipe["artifact"], "stdio." + recipe["artifact"], "stdio") for recipe in recipes}
hosted = [(item["id"], item["schema"], item["owner"]) for item in text["manifest"]["hostedArtifactKinds"]]
assert len(kinds) == len(hosted) == 6 and set(hosted) == kinds
assert text["packageId"] == "semio:stdio-text" and text["manifest"]["pluginId"] == "stdio-text"
assert text["manifest"]["dependencies"] == [{"pluginId": "stdio", "version": "=0.1.0"}]
assert not text["manifest"]["artifactKinds"]
assert len(core["manifest"]["apps"]) == 2 and {(app["id"], app["role"]) for app in core["manifest"]["apps"]} == {("s.stdio.md@commonmark/*#editor", "editor"), ("s.stdio.md@commonmark/*#viewer", "viewer")}
assert kinds <= {(item["id"], item["schema"], "stdio") for item in core["manifest"]["artifactKinds"]}
selected = (hub / "🤖️generated/🧩️composition/🦀️.rs").read_text().split("fn selected_contributions()", 1)[1].split("fn ", 1)[0]
for artifact in {recipe["artifact"] for recipe in recipes}:
    assert f"semio_s_artifact_stdio_{artifact}::contribution()" in selected
catalog = json.loads((hub / "🔌️plugin/📇️catalog/📜️native-codec-factories.json").read_text())
assert catalog["plugin_id"] == "stdio" and catalog["package_id"] == "semio:stdio"
expected_factories = {(recipe["artifact"], factory["factoryId"]) for recipe in recipes for factory in recipe["nativeFactories"]}
actual_factories = [(item["artifact"], item["factory_id"]) for item in catalog["receipts"] if item["artifact"] in {recipe["artifact"] for recipe in recipes}]
assert len(expected_factories) == len(actual_factories) == 6 and set(actual_factories) == expected_factories
print(f"{len(actual)} exact app roles; {len(hosted)} hosted kinds; exact dependency; Markdown pair; {len(core['manifest']['artifactKinds'])} core kinds; six exact core native codec receipts")
