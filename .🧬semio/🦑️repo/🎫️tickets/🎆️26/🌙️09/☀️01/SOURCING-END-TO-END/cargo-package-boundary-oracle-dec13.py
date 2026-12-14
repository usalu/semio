import json
import sqlite3
import sys
import tomllib
from pathlib import Path, PurePosixPath


fixture = json.loads(Path(__file__).with_name("cargo-package-boundary-cases-dec13.json").read_text())
manifests = {key: tomllib.loads(value) for key, value in fixture["manifests"].items()}
database = sqlite3.connect(":memory:")
database.executescript(
    "create table indexed (name text, manifest text, available boolean);"
    "create table nested (name text, manifest text);"
)
database.executemany(
    "insert into indexed values (?, ?, ?)",
    [(row["name"], row["manifest"], row["manifest"] in manifests) for row in fixture["index"]],
)
for workspace in tomllib.loads(fixture["workspace"])["workspace"]["exclude"]:
    if "*" in workspace:
        continue
    workspace_path = PurePosixPath(workspace)
    owner_path = str(workspace_path / "Cargo.toml")
    owner = manifests[owner_path]
    for package in [owner_path, *(str(workspace_path / member / "Cargo.toml") for member in owner["workspace"]["members"])]:
        details = manifests.get(package, {}).get("package")
        if details:
            database.execute("insert into nested values (?, ?)", (details["name"], package))

for case in fixture["cases"]:
    results = []
    for name in case["names"]:
        indexed = database.execute("select manifest, available from indexed where name = ?", (name,)).fetchall()
        nested = database.execute("select distinct manifest, 1 from nested where name = ?", (name,)).fetchall()
        choices = indexed if indexed else nested
        if len(choices) == 1 and choices[0][1]:
            results.append(choices[0][0])
    assert results == case["expected"], case

source = Path(sys.argv[1]).read_text()
assert "pub fn manifests(root: &Path, names: &[String]) -> Vec<String>" in source
assert "locate(root, &names, true).into_iter().flatten()" in source
assert "strip_prefix(normal(root))" in source
print(f"SQLite and TOML matched {len(fixture['cases'])} package-boundary selections")
