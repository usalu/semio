"""🧪 Run the digest-verified browser and mounted native checks after the current CAD build."""

import argparse
import hashlib
import os
import subprocess
import sys
import time
from pathlib import Path


TICKET = Path(__file__).absolute().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]
PREVIOUS = "550b7b8700b528f9ae5725204d429cf7714e944d5d0ee6337df546b79e6c3c74"


def wait_for(pid):
    if not pid:
        return
    while True:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return
        time.sleep(2)


def browser(environment):
    return subprocess.run(["sh", str(TICKET / "stage-all.sh"), "--split"], cwd=ROOT, env=environment).returncode


def native_editor(memory):
    manifest = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
    run = ["sh", str(TICKET / "admit.sh"), str(memory), "1", "sh", str(TICKET / "link-probe.sh")]
    package = [str(manifest), "test", "-p", "semio-s-artifact-cad-cad-editor"]
    serial = ["--", "--test-threads=1", "--nocapture"]
    probe = "cad-demo-after-genesis-bind"
    print("Dispatching current native CAD Demo", flush=True)
    demo = subprocess.run([*run, probe, *package, "--test", "cad_editor_import_media", "the_demo_document_loads_within_its_record_budget", *serial], cwd=ROOT).returncode
    print(f"Native CAD Demo exit {demo}", flush=True)
    binding = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs"
    log = GENERATED / f"link-{probe}.log"
    mounted = demo
    if log.exists() and any(line.lstrip().startswith("Running ") and "cad_editor_import_media" in line for line in log.read_text(errors="replace").splitlines()):
        mounted = subprocess.run([sys.executable, str(TICKET / "run-native-cad-followup.py"), probe, "cad-native-mounted-current", "geometry_media_and_owners::", str(binding)], cwd=ROOT).returncode
        print(f"Current mounted CAD laws exit {mounted}", flush=True)
    else:
        print("Mounted CAD laws require a freshly linked test executable", flush=True)
    print("Dispatching current native CAD history and view-model laws", flush=True)
    history = subprocess.run([*run, "cad-history-after-genesis-bind", *package, "--no-fail-fast", "--test", "cad_editor_history_convergence", "--test", "cad_editor_view_model", *serial], cwd=ROOT).returncode
    print(f"Current native CAD history and view-model exit {history}", flush=True)
    return demo or mounted or history


def native_viewer():
    viewer = subprocess.run(["sh", str(TICKET / "native-viewer-bounded.sh")], cwd=ROOT).returncode
    print(f"Current native CAD viewer exit {viewer}", flush=True)
    return viewer


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", nargs="?", type=int)
    parser.add_argument("--native-editor-only", action="store_true")
    parser.add_argument("--native-editor-memory", type=int, default=5120)
    parser.add_argument("--private-probe", type=int)
    parser.add_argument("--previous", default=PREVIOUS)
    args = parser.parse_args()
    if args.native_editor_only:
        return native_editor(args.native_editor_memory)
    if args.build is None:
        parser.error("supply a build process ID or --native-editor-only")
    wait_for(args.build)
    with (GENERATED / "native-wasm" / "semio_hub_cad_component.wasm").open("rb") as component:
        digest = hashlib.file_digest(component, "sha256").hexdigest()
    if digest == args.previous:
        print("The current compiler did not export a new product component", flush=True)
        return 2
    wait_for(args.private_probe)
    print(f"Staging rebuilt component {digest}", flush=True)
    environment = {**os.environ, "CAD_ARCHIVE_PROBE": "1", "CAD_ARCHIVE_DIAGNOSTICS": "1"}
    trial = {**environment, "LANGS": "en", "CAD_JOURNEY_CASES": "cad-journey"}
    check = browser(trial)
    print(f"Cold English CAD archive exit {check}", flush=True)
    if check == 0:
        bilingual = {**environment, "LANGS": "en de", "CAD_JOURNEY_CASES": "cad-journey cad-journey-editing cad-journey-history cad-journey-viewer cad-journey-io"}
        check = browser(bilingual)
        print(f"Bilingual CAD acceptance exit {check}", flush=True)
    editor = native_editor(args.native_editor_memory)
    viewer = native_viewer()
    return check or editor or viewer


if __name__ == "__main__":
    raise SystemExit(main())
