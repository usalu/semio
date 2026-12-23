# 🔮️ Independent oracle of the rule "a covered source is what the snapshot holds": it answers every request of the fixture from two plain directory trees.
import json, pathlib, sys, tempfile

case = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
with tempfile.TemporaryDirectory() as directory:
    live, frozen = pathlib.Path(directory, "live"), pathlib.Path(directory, "frozen")
    for root in (live, frozen):
        for name, text in case["frozen"].items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text, encoding="utf-8")
    for name, text in case["live"]["write"].items():
        (live / name).parent.mkdir(parents=True, exist_ok=True)
        (live / name).write_text(text, encoding="utf-8")
    for name in case["live"]["remove"]:
        (live / name).unlink()

    def serve(name):
        if {"node_modules", "🤖️generated"} & set(pathlib.PurePosixPath(name).parts):
            return (live / name).read_text(encoding="utf-8")
        return (frozen / name).read_text(encoding="utf-8") if (frozen / name).is_file() else None

    for request, marker in case["served"].items():
        assert marker in serve(request[1:]), request
    for name in case["refused"]:
        assert (live / name).is_file() and serve(name) is None, name
    for request, marker in case["interactive"].items():
        assert marker in (live / request[1:]).read_text(encoding="utf-8"), request
