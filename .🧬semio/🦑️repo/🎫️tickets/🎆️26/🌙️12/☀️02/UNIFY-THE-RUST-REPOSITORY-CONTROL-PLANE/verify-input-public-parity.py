import copy
import json
import pathlib
import sys

contract = json.loads(pathlib.Path(__file__).with_name("input-public-parity-contract.json").read_text())

def verify(observations):
    expected = {(c["name"], lang): c for c in contract["cases"] for lang in contract["languages"]}
    assert len(observations) == len(expected)
    seen = set()
    for row in observations:
        key = (row["case"], row["language"])
        assert key in expected and key not in seen
        seen.add(key)
        assert row["target"] == expected[key]["target"]
        left, right = row["retained"], row["native"]
        assert left["exit"] == right["exit"] == expected[key]["exit"]
        assert left["stdout"] == right["stdout"]
        assert left["exit"] == 0 or left["stdout"] == ""
        assert left["terminal"] == right["terminal"]
        facts = row["evidence"]
        assert set(facts) == set(contract["requiredEvidence"])
        assert all(isinstance(value, str) and value for value in facts.values())
        assert facts["selection"] == row["target"]
        assert facts["graph-identity"] == row["publishedGraphIdentity"]
        assert facts["release"] == "released"
    assert seen == set(expected)

if sys.argv[1:] == ["--self-test"]:
    rows = []
    for case in contract["cases"]:
        for language in contract["languages"]:
            outcome = {"exit": case["exit"], "stdout": "{}\n" if case["exit"] == 0 else "", "terminal": "" if case["exit"] == 0 else "refused"}
            evidence = {k: "observed" for k in contract["requiredEvidence"]}
            evidence.update({"selection": case["target"], "graph-identity": "sha256:test", "release": "released"})
            rows.append({"case": case["name"], "language": language, "target": case["target"], "retained": outcome, "native": copy.deepcopy(outcome), "evidence": evidence, "publishedGraphIdentity": "sha256:test"})
    verify(rows)
    for mutate in (lambda r: r[0]["native"].update(stdout="changed"), lambda r: r[0]["evidence"].update(selection="wrong"), lambda r: r[0]["evidence"].update(**{"graph-identity":"foreign"}), lambda r: r[0]["evidence"].update(release="held"), lambda r: r.pop()):
        bad = copy.deepcopy(rows)
        mutate(bad)
        try:
            verify(bad)
        except AssertionError:
            continue
        raise AssertionError("negative mutation was accepted")
    print("contract validator: 12 synthetic observations and 5 negative mutations passed; no native execution claimed")
else:
    verify(json.loads(pathlib.Path(sys.argv[1]).read_text()))
    print("public input observations satisfy parity contract")
