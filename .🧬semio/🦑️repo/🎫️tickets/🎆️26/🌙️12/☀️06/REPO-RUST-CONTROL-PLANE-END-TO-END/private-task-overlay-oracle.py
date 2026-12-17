"""🧮 Check the literal private overlay fixture closure with SQLite."""
from pathlib import Path
import json
import sqlite3

fixtures = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests")
planning = json.loads((fixtures / "task-plan.json").read_text(encoding="utf-8"))
vectors = json.loads((fixtures / "private-task-overlay.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.executescript("""
        CREATE TABLE owners (source, target);
        CREATE TABLE requirements (project, target, requirement);
        CREATE VIEW dependencies AS
            SELECT project || ':' || target AS owner, project || ':' || requirement AS prerequisite
              FROM requirements WHERE substr(requirement, 1, 1) <> '^'
            UNION
            SELECT project || ':' || requirements.target, owners.target || ':' || substr(requirement, 2)
              FROM requirements JOIN owners ON requirements.project = owners.source
             WHERE substr(requirement, 1, 1) = '^';
    """)
    db.executemany("INSERT INTO owners VALUES (?, ?)", ((row["source"], row["target"]) for row in planning["graph"]["edges"]))
    db.executemany("INSERT INTO requirements VALUES (?, ?, ?)", (
        (name, target, requirement)
        for name, project in planning["graph"]["projects"].items()
        for target, operation in project["targets"].items()
        for requirement in operation.get("dependsOn", [])
        if isinstance(requirement, str)
    ))
    for case in (case for case in vectors["cases"] if case["name"] in ("closure", "direct", "missing")):
        project, target, configuration = case["args"][1].split(":")
        rows = db.execute("""
            WITH RECURSIVE selected(task) AS (
                VALUES (?)
                UNION SELECT prerequisite FROM dependencies JOIN selected ON owner=task WHERE NOT ?
            )
            SELECT task || ':' || ?, substr(task, 1, instr(task, ':') - 1) FROM selected
        """, (f"{project}:{target}", "--exclude-dependencies" in case["args"], configuration)).fetchall()
        resolved = set(owner for _, owner in rows).issubset(case["owners"])
        assert resolved == (case["verdict"] == "ok"), case
        if resolved:
            expected = case.get("selected")
            if expected is None:
                reference = next(row for row in planning["cases"] if row["name"] == case["expected"])
                expected = json.loads(reference["expected"])["tasks"]["tasks"]
            assert set(task for task, _ in rows) == set(expected), case
print(f"SQLite {sqlite3.sqlite_version}: closure, direct selection and missing owner match")
