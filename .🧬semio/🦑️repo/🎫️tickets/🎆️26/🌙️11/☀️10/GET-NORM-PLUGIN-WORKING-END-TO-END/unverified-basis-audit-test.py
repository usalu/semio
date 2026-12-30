"""🧪️ The audit follows citations into helpers and reports what it cannot follow as undecided. `python3 -I unverified-basis-audit-test.py`."""

import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "unverified-basis-audit.py"
RUST = '''
const GAMMA: &str = "ndp.en0001.gamma";
fn utilization_check(id: String, factors: &[&str]) -> CheckResult {
    CheckResult::assess(id).ndps(factors).build()
}
fn info_check(id: String) -> CheckResult {
    CheckResult::assess(id).ndp_reads().build()
}
fn bending(out: &mut Vec<CheckResult>) {
    out.push(utilization_check("en0001.6.1.bending".into(), &[GAMMA]));
}
fn shear(out: &mut Vec<CheckResult>, factors: &[&str]) {
    out.push(utilization_check("en0001.6.2.shear".into(), factors));
}
fn note(out: &mut Vec<CheckResult>) {
    out.push(info_check("en0001.6.3.note".into()));
}
fn plain(out: &mut Vec<CheckResult>) {
    out.push(CheckResult::assess("en0001.6.4.plain").build());
}
'''
CHECKS = {"bending": "en0001.6.1.bending", "shear": "en0001.6.2.shear", "note": "en0001.6.3.note", "plain": "en0001.6.4.plain", "unknown": "en0001.9.9.unknown"}


class Audit(unittest.TestCase):
    def test_helpers_are_followed_and_the_unknown_is_never_clean(self):
        with tempfile.TemporaryDirectory() as directory:
            norm = pathlib.Path(directory) / "✏️s/🔌️plugins/📕️norm"
            registry = norm / "⚖️compliance/📜️annex-and-tables/🔖️ndp"
            tests = norm / "🗿️artifacts/en0001/✳️any/🧪️tests/outcome"
            registry.mkdir(parents=True)
            tests.mkdir(parents=True)
            (registry / "🔣️.json").write_text(json.dumps({"entries": [{"id": "ndp.en0001.gamma", "status": "unverified"}]}), encoding="utf8")
            (norm / "🗿️artifacts/en0001/🦀️.rs").write_text(RUST, encoding="utf8")
            rows = "".join(f"| {name} | norm://none.json | {check} | pass |\n" for name, check in CHECKS.items())
            (tests / "🥒️.feature").write_text(f'When the check "<check>" is evaluated\n| id | fixture | check | status |\n{rows}', encoding="utf8")
            found = json.loads(subprocess.run([sys.executable, "-I", str(SCRIPT), directory], capture_output=True, check=True, encoding="utf8").stdout)["en0001"]
        self.assertEqual([row["row"] for row in found["passRowsCitingUnverified"]], ["bending"])
        self.assertEqual(sorted(found["passRowsUndecided"]), ["note", "shear", "unknown"])
        self.assertEqual(found["passRows"], len(CHECKS))


if __name__ == "__main__":
    unittest.main()
