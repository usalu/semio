"""🧬 Puts every compiled Rust source of the stage outside the kept folders back to one sealed cut, so the framework is one consistent state. Usage: CLOSURE_ROOT=<stage> stage-base.py <cut> <kept prefix> [...]"""
import importlib.util, pathlib, shutil, sys

here = pathlib.Path(__file__).resolve()
spec = importlib.util.spec_from_file_location("drift", here.with_name("closure-drift.py"))
drift = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drift)
cut, kept = pathlib.Path(sys.argv[1]), tuple(sys.argv[2:])
for turn in range(6):
    files, changed = drift.sources(drift.closure()), 0
    for path in {*files, *drift.ABSENT}:
        source, target = cut / path, drift.ROOT / path
        if path.startswith(kept) or not source.is_file() or (target.is_file() and source.read_bytes() == target.read_bytes()):
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.exists():
            target.unlink()
        shutil.copyfile(source, target)
        print("restored", path[-120:])
        changed += 1
    if not changed:
        break
