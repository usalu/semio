"""🛂️ Independent oracle of the check-station law: reads the committed fixture and verifies utilization == max(stations) (at least 1 on failure) and the position bounds. Usage: python3 -I 🐍️.py"""
import contextlib
import io
import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent


def main():
    report = json.loads((root / "🧫️fixtures" / "🔬️check-report" / "🔣️.json").read_text())
    seen = 0
    for check in report["checks"]:
        stations = check["stations"]
        if not stations:
            continue
        seen += 1
        top = max(s["utilization"] for s in stations)
        assert abs(check["utilization"] - (max(top, 1.0) if check["status"] == "Fail" else top)) < 1e-12, check["id"]
        for s in stations:
            assert 1 <= len(s["at"]) <= 3 and s["utilization"] >= 0
            assert len(s["at"]) > 1 or 0.0 <= s["at"][0] <= 1.0
    assert seen > 0
    print(json.dumps({"checksWithStations": seen}))
    return 0


def adapter():
    from semio_repo_test import Adapter, Outcome

    def serve(law):
        def handle(ctx):
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = law()
            if code:
                raise AssertionError(out.getvalue())
            return Outcome({"law": ctx.scenario["id"], "violations": 0})

        return handle

    return Adapter("python").subject("check-stations-govern-utilisation", serve(main))


if __name__ == "__main__":
    sys.exit(main())
