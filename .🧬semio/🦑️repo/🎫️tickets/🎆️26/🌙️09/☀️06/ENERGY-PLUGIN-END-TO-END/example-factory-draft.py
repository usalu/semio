"""🏗️ Generates the detached lazy example-factory change from one checked source cut."""

import difflib
import json
import re
import sqlite3
import sys
from pathlib import Path

TICKET = Path(__file__).parent
OWNER = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
EXAMPLES = OWNER / "📚️examples-and-manifest/🦀️.rs"
TESTS = OWNER / "🧪️tests/🔬️unit/🦀️.rs"
LAWS = OWNER / "🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs"
ROOT = Path(sys.argv[1]).resolve()
FIXTURE = json.loads((TICKET / "example-factory.fixture.json").read_text())


def changed(source, before, after):
    """🪛️ Replaces one owned source anchor and rejects ambiguous or drifted inputs."""
    assert source.count(before) == 1, before
    return source.replace(before, after)


def lazy_catalogue(source):
    """📚️ Keeps the exact roster order and defers every model creator."""
    source = changed(source, "//#region 📚️Examples\n", "//#region 📚️Examples\ntype ExampleEntry = (&'static str, &'static str, fn() -> crate::model::Model);\n\n")
    source = changed(source, "pub(super) fn example_rows() -> Vec<(&'static str, &'static str, crate::model::Model)> {", "pub(super) fn example_rows() -> &'static [ExampleEntry] {")
    start = source.index("    vec![", source.index("pub(super) fn example_rows"))
    end = source.index("    ]\n}", start)
    roster = source[start:end]
    names = re.findall(r"\((\w+)::ID, \1::LABEL_EN, \1::model\(\)\)", roster)
    assert names == FIXTURE["order"]
    source = source[:start] + roster.replace("vec![", "&[", 1).replace("::model()", "::model") + source[end:]
    source = changed(source, "    example_rows()\n        .into_iter()\n        .map(|(id, label, model)| {\n            let document = EnergyModelSnapshot::weathered_document_value(&model, &example_weather());", "    let weather = example_weather();\n    example_rows()\n        .iter()\n        .map(|&(id, label, make_model)| {\n            let document = EnergyModelSnapshot::weathered_document_value(&make_model(), &weather);")
    source = changed(source, "example_rows().into_iter().find(|(id, _, _)| *id == example_id).map(|(_, _, model)| model)", "example_rows().iter().find(|(id, _, _)| *id == example_id).map(|&(_, _, make_model)| make_model())")
    return changed(source, "example_rows().into_iter().map(|(id, label, _)| semio_plugin::ActionArgOption", "example_rows().iter().map(|&(id, label, _)| semio_plugin::ActionArgOption")


def verify_fixture():
    """🧾️ Checks the independent cardinality law across selection, declaration and document export."""
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE fixture (id TEXT PRIMARY KEY)")
        database.executemany("INSERT INTO fixture VALUES (?)", [(name,) for name in FIXTURE["order"]])
        for case in FIXTURE["cases"]:
            count, = database.execute("SELECT CASE ? WHEN 'documents' THEN (SELECT COUNT(*) FROM fixture) WHEN 'model' THEN (SELECT COUNT(*) FROM fixture WHERE id = ?) ELSE 0 END", (case["request"], case["id"])).fetchone()
            assert count == case["calls"], case


before = {path: (ROOT / path).read_text() for path in (EXAMPLES, TESTS, LAWS)}
after = {
    EXAMPLES: lazy_catalogue(before[EXAMPLES]),
    TESTS: changed(before[TESTS], "let (id,_,example)=example_rows().into_iter().next().unwrap();", "let &(id,_,make_example)=example_rows().first().unwrap();let example=make_example();"),
    LAWS: changed(before[LAWS], "for (id, _, model) in example_rows() {", "for &(id, _, make_model) in example_rows() {\n        let model = make_model();"),
}
verify_fixture()
patch = "".join("".join(difflib.unified_diff(before[path].splitlines(True), after[path].splitlines(True), f"a/{path}", f"b/{path}")) for path in before)
output = TICKET / "🗑️generated"
output.mkdir(exist_ok=True)
(output / "example-factory-draft.patch").write_text(patch)
print(json.dumps({"files": len(after), "roster": len(FIXTURE["order"]), "cases": len(FIXTURE["cases"]), "ownerBytesDelta": len(after[EXAMPLES].encode()) - len(before[EXAMPLES].encode())}))
