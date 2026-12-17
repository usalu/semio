import hashlib
import json
import os
from pathlib import Path
import runpy
import sys

here = Path(__file__).resolve().parent
workspace = here.parents[6]
generated = here / "🗑️generated"
initial_attempt = "hub-c121-cold-after-collector-dec17"
source = "c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0"
scheduler = "96c52d35cb68e7e4622e8a66f4b40bb3f6bfb07fcd8e62d710add5fe8f95fedc"


def main():
    flags = sys.argv[1:]
    if len(flags) != len(set(flags)) or set(flags) - {"--preflight", "--retry-bootstrap", "--retry-held-store", "--retry-closed"}:
        raise SystemExit("Expected --preflight and one retry option at most")
    preflight = "--preflight" in flags
    retry = "--retry-bootstrap" in flags
    held_store_retry = "--retry-held-store" in flags
    closed_retry = "--retry-closed" in flags
    if sum((retry, held_store_retry, closed_retry)) > 1:
        raise SystemExit("Choose one retry option")
    attempt = initial_attempt + ("-held-store" if held_store_retry else "-retry" if retry else "")
    guards = runpy.run_path(str(here / "hub-held-c121-dec17.py"))
    owners = (
        ("hub-held-c121-dec17", 143),
        ("hub-held-c121-dec17-warm", 1),
        ("hub-held-c121-dec17-warm-promoted", 1),
        ("hub-held-c121-dec17-warm-promoted-parser", 143),
        ("hub-held-c121-dec17-warm-promoted-parser-current", 1),
    ) + (((initial_attempt, 75),) if retry or held_store_retry or closed_retry else ())
    if held_store_retry or closed_retry:
        owners += ((initial_attempt + "-retry", 1),)
    if closed_retry:
        owners += ((initial_attempt + "-held-store", 1),)
        serial = 4
        while True:
            attempt = f"{initial_attempt}-{serial}"
            prior = generated / (attempt + "-owner")
            if not os.path.lexists(prior):
                break
            status = int((prior / "owner.exit").read_text())
            if status not in (1, 75):
                raise RuntimeError(f"Existing cold Hub attempt has a different terminal outcome: {status}")
            owners += ((attempt, status),)
            serial += 1
    guards["verify_closed_owners"](
        tuple((generated / (name + "-owner"), status) for name, status in owners),
        extra_pids=(22805, 27402, 28700, 21279, 23072, 25551, 30964),
    )
    guards["ensure_ports"]((8791, 6084))
    land = Path.home() / ".lv"
    for digest, pid in ((source, 29220), (scheduler, 34347)):
        os.kill(pid, 0)
        rows = land / "o/3f08/c" / digest[:12] / ".snapshot.rows"
        if hashlib.sha256(rows.read_bytes()).hexdigest() != digest:
            raise RuntimeError("Held source identity changed")
    for path in (generated / "recovered-rust-dec17.img", generated / "unmounted-rust-device-dec17.img.gz"):
        if os.path.lexists(path):
            raise RuntimeError(f"Native Rust material must be assessed before a cold launch: {path.name}")
    modules = (workspace / "node_modules").resolve(strict=True)
    if workspace / ".cache/b/d/m/j" not in modules.parents or json.loads((modules / "@iarna/toml/package.json").read_text())["version"] != "2.2.5":
        raise RuntimeError("Managed Hub dependencies are unavailable")
    if os.path.lexists(generated / (attempt + "-owner")):
        raise RuntimeError("This Hub attempt already has an owner")
    if preflight:
        print("Cold Hub preflight verified for the held source and scheduler")
        return
    trace = generated / (attempt + ".trace")
    trace.touch(mode=0o600, exist_ok=False)
    os.environ.pop("SEMIO_UNIT_CACHE", None)
    os.environ.pop("SEMIO_REPO_SEAL", None)
    os.environ.update({
        "SEMIO_PRODUCTS_PARTITION_GENERATION": "hub1",
        "SEMIO_UNIT_CACHE_REMOTE": "off",
        "SEMIO_UNIT_CACHE_STAGE_TRACE": str(trace),
        "SEMIO_DIAGNOSTICS": "timing",
        "SEMIO_REPO_PROFILE": "json",
        "SEMIO_LAND_CACHE": str(land),
        "S_HUB_EXACT_SOURCE_CUT": source,
        "S_HUB_SCHEDULER_CUT": scheduler,
    })
    sys.argv = [str(here / "hub-user-route-supervisor.py"), attempt]
    runpy.run_path(sys.argv[0], run_name="__main__")


if __name__ == "__main__":
    main()
