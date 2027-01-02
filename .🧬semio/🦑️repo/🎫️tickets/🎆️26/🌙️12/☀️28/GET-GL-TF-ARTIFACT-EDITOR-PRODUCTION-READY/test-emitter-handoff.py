"""🧪️ Verify that emitter handoff waits for the exact publication event."""

import json
from pathlib import Path
import runpy
import tempfile


def main():
    ticket = Path(__file__).resolve().parent
    module = runpy.run_path(str(ticket / "resume-release-after-emitter.py"))
    checkpoint = module["checkpoint"]
    components_still_waiting = module["components_still_waiting"]
    cases = json.loads((ticket / "emitter-handoff-cases.json").read_text())
    with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="em-") as directory:
        log = Path(directory) / "probe.log"
        for case in cases:
            log.write_text("\n".join(case["lines"]) + "\n")
            assert checkpoint(log, "old-attempt") == case["published"], case["name"]
        cases = json.loads((ticket / "component-handoff-cases.json").read_text())
        for case in cases:
            log.write_text("\n".join(case["lines"]) + "\n")
            assert components_still_waiting(log) == case["waiting"], case["name"]
    print("Passed emitter checkpoint and component handoff cases.")


if __name__ == "__main__":
    main()
