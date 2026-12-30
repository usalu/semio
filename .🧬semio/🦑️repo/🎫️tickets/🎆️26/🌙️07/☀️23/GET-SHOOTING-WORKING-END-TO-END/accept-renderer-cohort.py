"""🧪️ Verify the receipt-pinned renderer candidate without installing it."""
from argparse import ArgumentParser
from pathlib import Path
from subprocess import CalledProcessError
import json
import runpy
import time

TICKET = Path(__file__).resolve().parent
release = runpy.run_path(str(TICKET / "release-after-native.py"))
stage = runpy.run_path(str(TICKET / "stage-accessibility-update.py"))
acceptance = runpy.run_path(str(TICKET / "accept-startup-update.py"))
parser = ArgumentParser()
parser.add_argument("--stage-status", type=Path)
parser.add_argument("--install", action="store_true")
args = parser.parse_args()
if args.stage_status:
    print("Waiting for the stage producer", flush=True)
    release["wait_for_native"](args.stage_status)
generated = TICKET / "🗑️generated"
candidate = generated / "p"
checkpoint = generated / "renderer-stage.json"
record = json.loads(checkpoint.read_bytes())
receipt = release["sha"](candidate / ".semio-site.json")
pin = release["sha"](checkpoint)
release["verify_stage_inputs"](stage["WORKSPACE"], checkpoint, pin, candidate, receipt)
if receipt != record["receiptSha256"]: raise ValueError("Candidate differs from the stage checkpoint")
started = time.time_ns() // 1_000_000
failures = []
verified = None
try:
    release["run"]([*release["BROWSER"], *release["PYTHON"], TICKET / "run-browser-acceptance.py", candidate, "--receipt-sha256", receipt, "--case", "layer-opacity", "--case", "geometry"])
except CalledProcessError as error:
    failures.append(("geometry and layer opacity", error.returncode))
try:
    verified = acceptance["main"](["--sibling", str(stage["SIBLING"]), "--candidate", str(candidate), "--journey-output", str(generated / "journey")])
except (CalledProcessError, ValueError) as error:
    failures.append(("normal acceptance", str(error)))
release["verify_stage_inputs"](stage["WORKSPACE"], checkpoint, pin, candidate, receipt)
if release["sha"](candidate / ".semio-site.json") != receipt: raise ValueError("Candidate receipt changed during diagnostics")
if failures: raise ValueError(f"Candidate diagnostics failed: {failures}")
if verified != receipt: raise ValueError("Full browser acceptance returned a different receipt")
print(f"Renderer cohort accepted for {receipt}", flush=True)
if args.install:
    installer = runpy.run_path(str(TICKET / "install-accepted-pages.py"))
    publisher = stage["WORKSPACE"] / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts"
    installer["main"]([
        "--native-core-sha256", "826cf9f5ca744bf6164ac88f5f6826efad189d5682fe3d2ae27fd697e6dea23b",
        "--sibling", str(stage["SIBLING"]), "--candidate", str(candidate), "--candidate-sha256", receipt,
        "--stage-inputs", str(checkpoint), pin, "--destination", str(stage["WORKSPACE"].parent / "3d-to-2d.semio-tech.com"),
        "--prior", str(generated / "b/.semio-site.json"), "--prior-sha256", "a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673",
        "--core", str(stage["CORE"]), "--publisher", str(publisher), "--plan", str(generated / "p.log"),
        "--journey-output", str(generated / "journey"),
    ], accepted_run={"startedAtMs": started, "receiptSha256": receipt})
