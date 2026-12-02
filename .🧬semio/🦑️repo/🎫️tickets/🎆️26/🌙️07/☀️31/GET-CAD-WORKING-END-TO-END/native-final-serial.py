"""🧪 Run native CAD viewer and descriptor checks after the editor releases its Cargo artifact lock."""

import os
import subprocess
import time
from pathlib import Path


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]


def run(label, command, environment):
    with (GENERATED / f"final-native-{label}.log").open("w") as log:
        code = subprocess.run(command, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT).returncode
        print(f"Current native CAD {label} exit {code}", file=log, flush=True)
    return code


def main():
    editor = GENERATED / "final-native-editor.log"
    deadline = time.monotonic() + 7200
    while "Current native CAD editor exit " not in editor.read_text():
        if time.monotonic() >= deadline:
            raise TimeoutError("The editor did not release its Cargo target")
        time.sleep(5)

    editor_package = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
    demo = run("demo-serial", [
        "sh", str(TICKET / "admit.sh"), "3584", "1", "sh", str(TICKET / "link-probe.sh"),
        "cad-demo-owned-genesis-witness", editor_package, "test", "-p", "semio-s-artifact-cad-cad-editor",
        "--test", "cad_editor_import_media", "the_demo_document_loads_within_its_record_budget", "--", "--test-threads=1", "--nocapture",
    ], {**os.environ, "CAD_OVER_PCT": "170", "CAD_CAP_MB": "6144"})
    viewer = run("viewer-serial", ["sh", str(TICKET / "native-viewer-bounded.sh")], {
        **os.environ, "CAD_VIEWER_MEMORY_MB": "3584", "CAD_VIEWER_OVER_PCT": "170", "CAD_VIEWER_MAX_TREE_MB": "6144",
    })
    manifest = "🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust"
    descriptor = run("descriptor-serial", [
        "sh", str(TICKET / "admit.sh"), "3584", "1", "sh", str(TICKET / "link-probe.sh"),
        "cad-component-descriptor-current", manifest, "test", "-p", "semio-hub-cad-component", "--lib",
        "descriptor_is_fresh", "--", "--test-threads=1", "--nocapture",
    ], {**os.environ, "CAD_OVER_PCT": "170", "CAD_CAP_MB": "6144"})
    return viewer or descriptor or demo


if __name__ == "__main__":
    raise SystemExit(main())
