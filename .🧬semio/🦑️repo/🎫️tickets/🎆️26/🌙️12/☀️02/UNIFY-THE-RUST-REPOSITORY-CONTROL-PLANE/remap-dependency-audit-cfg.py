"""🧭️ Attribute locked unit-graph records using previously read exact compiler cfgs."""

import json
from pathlib import Path
import sys

generated = Path(sys.argv[1])
previous = generated / "follow-up-retry"
for prior, current in [("msvc", "msvc"), ("linux", "linux-arm")]:
    old_graph = json.loads((previous / f"{prior}-units.log").read_text())["units"]
    old_cfg = json.loads((previous / f"{prior}-cfg.json").read_text())
    new_graph = json.loads((generated / f"dependency-facts-{current}-units.log").read_text())["units"]
    def profile(unit):
        flags = unit["profile"]
        return (unit["platform"], unit["mode"], flags["name"], flags["debug_assertions"],
                flags["overflow_checks"], flags["panic"])

    def keyed(unit):
        return (unit["pkg_id"], unit["target"]["name"], profile(unit))

    rows = {keyed(unit): old_cfg[str(index)] for index, unit in enumerate(old_graph)}
    by_profile = {}
    for index, unit in enumerate(old_graph):
        by_profile.setdefault(profile(unit), old_cfg[str(index)])
        assert sorted(by_profile[profile(unit)]) == sorted(old_cfg[str(index)]), profile(unit)
    cfg = {str(index): rows[keyed(unit)] if keyed(unit) in rows else by_profile[profile(unit)]
           for index, unit in enumerate(new_graph)}
    (generated / f"dependency-facts-{current}-cfg.json").write_text(json.dumps(cfg))
