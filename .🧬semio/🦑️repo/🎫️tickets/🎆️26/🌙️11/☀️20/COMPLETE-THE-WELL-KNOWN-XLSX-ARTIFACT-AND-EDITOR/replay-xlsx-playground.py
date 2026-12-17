import argparse
import json
import os
import subprocess
from pathlib import Path


parser = argparse.ArgumentParser()
parser.add_argument("--retained-cut", required=False)
parser.add_argument("--emitter-from-cut")
parser.add_argument("--log", required=True)
args = parser.parse_args()

command = ["repo", "dev", "playground", "stdio-xlsx", "react", "prototype"]
emitter_cut = args.emitter_from_cut or args.retained_cut
if emitter_cut:
    directory = Path(".cache/b/p/m/c") / emitter_cut / "browser/prototype/modules/.c"
    pins = [json.loads((directory / member / "completion.json").read_text())["emitterPin"]
            for member in ("🗄️stdio", "💼️stdio-office")]
    if pins[0] != pins[1]:
        raise ValueError("The retained XLSX completion records disagree on their emitter")
    published = ":".join(pins[0][field] for field in ("binarySha256", "receiptSha256", "indexSha256"))
    command += ["--published-emitter", published]
command.append("--source-cut=" + args.retained_cut if args.retained_cut else "--source-cut")

ticket = Path(__file__).parent
artifacts = ticket / "🗑️generated"
artifacts.mkdir(exist_ok=True)
environment = os.environ | {"SEMIO_SERVICE_LAUNCHD": "off", "SEMIO_OFFLOAD": "distribute",
                            "CARGO_BUILD_JOBS": "2", "CARGO_INCREMENTAL": "0"}
with (artifacts / Path(args.log).name).open("w") as log:
    status = subprocess.run(command, env=environment, stdout=log, stderr=subprocess.STDOUT).returncode
    print(f"[xlsx-replay] exit {status}", file=log)
print("XLSX playground exit", status)
raise SystemExit(status)
