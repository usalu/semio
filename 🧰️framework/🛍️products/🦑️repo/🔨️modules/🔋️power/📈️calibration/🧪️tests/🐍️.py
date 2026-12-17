import json
import unittest
from pathlib import Path

import numpy as np


fixture = json.loads(Path(__file__).with_name("🧫️cases.json").read_text(encoding="utf-8"))


def oracle(row):
    """🔬 Uses NumPy population standard deviation and Pearson correlation for aligned observations."""
    watts = np.asarray([row.get("watts", value) for value in fixture["watts"]])
    candidates = []
    offset = row.get("offset", 0)
    for worker, source in row["workers"].items():
        cpu = [source] * len(watts) if isinstance(source, int) else fixture[source]
        paired_cpu = np.asarray(cpu[:row.get("truncate")][:max(0, len(watts) - offset)])
        paired_watts = watts[offset:offset + len(paired_cpu)]
        if len(paired_cpu) < max(12, 0.6 * len(watts)):
            continue
        if np.std(paired_cpu) < 3 or np.std(paired_watts) < 0.5:
            continue
        candidates.append((float(np.corrcoef(paired_watts, paired_cpu)[0, 1]), len(paired_cpu), worker))
    candidates.sort(key=lambda result: (-result[0], -result[1], result[2]))
    if not candidates:
        return "insufficient", None, None
    score, _, worker = candidates[0]
    if score < 0.65:
        return "weak", worker, score
    if len(candidates) > 1 and score - candidates[1][0] < 0.12:
        return "ambiguous", worker, score
    return "candidate", worker, score


class CalibrationOracleTest(unittest.TestCase):
    def test_decisions(self):
        for row in fixture["cases"]:
            with self.subTest(row["name"]):
                status, worker, score = oracle(row)
                self.assertEqual(status, row["status"])
                self.assertEqual(worker, row.get("first"))
                if "score" in row:
                    self.assertAlmostEqual(score, row["score"], places=10)


if __name__ == "__main__":
    unittest.main()
