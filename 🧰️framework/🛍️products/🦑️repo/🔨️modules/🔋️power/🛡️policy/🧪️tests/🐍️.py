import json
import sqlite3
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator


fixtures_path = Path(__file__).with_name("🧫️cases.json")
schema_path = fixtures_path.parent.parent / "🧬️input.schema.json"
schema = json.loads(schema_path.read_text(encoding="utf-8"))
fixtures = json.loads(fixtures_path.read_text(encoding="utf-8"))
validator = Draft202012Validator(schema)

query = """
WITH observations AS (
    SELECT idx, at, at - lag(at) OVER (ORDER BY idx) AS gap, eligible
    FROM samples
),
eligible_suffix AS (
    SELECT at FROM observations
    WHERE idx >= coalesce((SELECT max(idx) FROM observations WHERE gap > 45000), 0)
      AND idx > coalesce((SELECT max(idx) FROM observations WHERE NOT eligible), -1)
)
SELECT CASE WHEN
    NOT EXISTS (SELECT 1 FROM observations WHERE gap <= 0 OR at > :now)
    AND max(at) - min(at) >= 300000
    AND :now - max(at) <= 45000
    THEN 'cycle' ELSE 'hold' END
FROM eligible_suffix
"""


def oracle(observation):
    """🔍 Computes the expected decision using SQLite window and aggregate queries."""
    if not validator.is_valid(observation) or observation["lastAttempt"] is not None:
        return "hold"
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE samples (idx INTEGER PRIMARY KEY, at INTEGER, eligible BOOLEAN)")
        database.executemany(
            "INSERT INTO samples VALUES (?, ?, ?)",
            (
                (
                    index,
                    sample["at"],
                    all(sample[key] for key in ("on", "safe", "offline", "idle", "quorum"))
                    and not sample["maintenance"]
                    and sample["watts"] <= observation["maxWatts"],
                )
                for index, sample in enumerate(observation["samples"])
            ),
        )
        return database.execute(query, {"now": observation["now"]}).fetchone()[0]


class RecoveryPolicyOracleTest(unittest.TestCase):
    def test_decisions(self):
        Draft202012Validator.check_schema(schema)
        base = fixtures["base"]
        for fixture in fixtures["cases"]:
            with self.subTest(fixture["name"]):
                sampling = {**base["sampling"], **fixture.get("sampling", {})}
                samples = [
                    {"at": at, **base["observation"], **fixture.get("replace", {}).get(str(at), {})}
                    for at in range(sampling["first"], sampling["last"] + 1, sampling["interval"])
                    if at not in fixture.get("omit", [])
                ]
                input_data = {key: fixture.get(key, base[key]) for key in ("now", "maxWatts", "lastAttempt")}
                self.assertEqual(oracle({**input_data, "samples": samples}), fixture["expected"])


if __name__ == "__main__":
    unittest.main()
