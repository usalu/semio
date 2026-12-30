"""🔮️ Runs the oracle of each scenario and compares it with the subject's answer as ordered JSON: `python compare.py <subject.json> <tests folder>`; exit 1 on a difference. Used while `repo test-file` does not run (blocker g1-m03-542)."""
import importlib.util
import json
import sys
import types


class Outcome:
    """📤️ What an oracle answers."""

    def __init__(self, projection, **_):
        self.projection = projection


class Adapter:
    """🔌️ Collects the oracles of a test file."""

    def __init__(self, implementation):
        self.oracles = {}

    def oracle(self, scenario, run):
        self.oracles[scenario] = run
        return self


sys.modules["semio_repo_test"] = types.SimpleNamespace(Adapter=Adapter, Outcome=Outcome)
subject, folder = json.load(open(sys.argv[1])), sys.argv[2]
failed = total = 0
for test, scenarios in subject.items():
    spec = importlib.util.spec_from_file_location("case", f"{folder}/{test}/🐍️.py")
    case = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(case)
    oracles = case.adapter().oracles
    for scenario in sorted(set(scenarios) | set(oracles)):
        total += 1
        wanted = json.loads(json.dumps(oracles[scenario]({}).projection)) if scenario in oracles else None
        same = json.dumps(wanted) == json.dumps(scenarios.get(scenario)) or wanted == scenarios.get(scenario)
        failed += not same
        print("pass" if same else "FAIL", test, scenario, "" if same else f"\n  oracle  {json.dumps(wanted, ensure_ascii=False)[:700]}\n  subject {json.dumps(scenarios.get(scenario), ensure_ascii=False)[:700]}")
print(f"{total - failed} of {total} scenarios agree")
sys.exit(1 if failed else 0)
