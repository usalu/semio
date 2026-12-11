import json
import sqlite3
import tomllib
import unittest
from collections import defaultdict
from pathlib import Path


TICKET = Path(__file__).parent
REPO = next(path for path in TICKET.parents if (path / "🌎️hub/Cargo.lock").exists())
CASE = json.loads((TICKET / "sourcing-member-footprint.json").read_text())


class SourcingMemberFootprint(unittest.TestCase):
    def test_sourcing_retains_only_the_owned_member_factory(self):
        packages = tomllib.loads((REPO / "🌎️hub/Cargo.lock").read_text())["package"]
        edges = [(p["name"], d.split()[0]) for p in packages for d in p.get("dependencies", [])]
        successors = defaultdict(set)
        for parent, child in edges:
            successors[parent].add(child)
        pending = [CASE["owner"]]
        reachable = set()
        while pending:
            name = pending.pop()
            if name in reachable:
                continue
            reachable.add(name)
            pending.extend(successors[name])
        with sqlite3.connect(":memory:") as oracle:
            oracle.execute("CREATE TABLE dependency(parent TEXT, child TEXT)")
            oracle.executemany("INSERT INTO dependency VALUES (?, ?)", edges)
            rows = oracle.execute("""
                WITH RECURSIVE names(name) AS (
                    SELECT ? UNION SELECT child FROM dependency JOIN names ON parent = name
                ) SELECT name FROM names
            """, (CASE["owner"],))
            self.assertEqual(reachable, {name for name, in rows})
        self.assertIn(CASE["memberPackage"], reachable)
        self.assertFalse(CASE["unrelatedGroup"] in reachable, "Sourcing pulls in the full member registry")
        member_prefix = CASE["unrelatedGroup"] + "-"
        self.assertEqual({name for name in reachable if name.startswith(member_prefix) and name.endswith("-member")}, {CASE["memberPackage"]})


if __name__ == "__main__":
    unittest.main()
