import json
import sqlite3
import unittest
from pathlib import Path


cases = json.loads(Path(__file__).with_name("🧫️cases.json").read_text(encoding="utf-8"))

query = """
WITH fixture(data) AS (VALUES (json(:fixture))),
facts AS (
  SELECT coalesce(data ->> '$.age', 121000) AS age,
         coalesce(data ->> '$.addressAge', 121000) AS address_age,
         coalesce(data ->> '$.mesh', 'absent') AS mesh,
         coalesce(data ->> '$.ssh', 'absent') AS ssh,
         data ->> '$.publicAddress' IS NOT 1 AS private,
         data ->> '$.invalid' IS NOT NULL OR data ->> '$.cancelled' IS 1 AS unreadable,
         data ->> '$.marker' IS 1
           OR data ->> '$.retired' IS 1
           OR data ->> '$.ready' IS NOT NULL
           OR data ->> '$.upgrade' IS NOT NULL AS maintenance,
         coalesce(data ->> '$.stage', 'pause') = 'pause'
           AND coalesce(data ->> '$.poolLag', 0) <= 60000
           AND coalesce(data ->> '$.running', 0) = 0
           AND coalesce(data ->> '$.held', 0) = 0
           AND data ->> '$.omit' IS NULL
           AND data ->> '$.busy' IS NULL AS idle
    FROM fixture
),
evidence AS (
  SELECT age, mesh, ssh, idle, maintenance, NOT unreadable AND age >= 0 AS valid,
         private AND address_age <= 1800000 AND age <= 1800000 AS covered
    FROM facts
),
decision AS (
  SELECT valid AND covered AND age > 120000 AND mesh = 'absent' AND ssh = 'absent' AS offline,
         valid AND covered AND age <= 120000 AND 'reachable' IN (mesh, ssh) AS healthy,
         maintenance OR NOT valid AS maintenance, idle,
         CASE WHEN valid THEN 3000000 - age ELSE 0 END AS at
    FROM evidence
)
SELECT offline, offline AND idle AND NOT maintenance AS idle, maintenance, healthy, at FROM decision
"""


class EvidenceOracleTest(unittest.TestCase):
    def test_decisions(self):
        with sqlite3.connect(":memory:") as database:
            database.row_factory = sqlite3.Row
            for case in cases:
                with self.subTest(case["name"]):
                    actual = dict(database.execute(query, {"fixture": json.dumps(case)}).fetchone())
                    expected = {key: case.get(key, False) for key in ("offline", "idle", "maintenance", "healthy")}
                    expected["at"] = 0 if case.get("unknownTime") else 3_000_000 - case.get("age", 121_000)
                    self.assertEqual(actual, expected)


if __name__ == "__main__":
    unittest.main()
