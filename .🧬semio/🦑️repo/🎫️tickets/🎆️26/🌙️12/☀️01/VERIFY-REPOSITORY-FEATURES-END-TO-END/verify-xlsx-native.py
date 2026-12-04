import argparse
import os
from pathlib import Path
import subprocess
import sys

parser = argparse.ArgumentParser(description="Run one sealed XLSX verification gate through repo.")
parser.add_argument("mode", choices=("model", "central", "mounted", "mounted-case"))
parser.add_argument("run_name")
parser.add_argument("--case", help="Exact mounted_store test name")
args = parser.parse_args()
if Path(args.run_name).name != args.run_name or args.run_name in (".", ".."):
    parser.error("Use a single filename for the run name.")

if (args.mode == "mounted-case") != bool(args.case):
    parser.error("Use --case with mounted-case and supply the exact test name.")

artifact = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx").resolve()
name = "semio-s-artifact-stdio-xlsx-base"
command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--"]
if args.mode == "model":
    command.extend(("check", "--locked"))
    suffixes = ("model", "worksheet-edit", "worksheet-foundation")
elif args.mode == "central":
    command.extend(("test", "--locked", "-p", f"{name}-model", "--test", "central_diff_owner"))
    suffixes = ()
elif args.mode == "mounted-case":
    command.extend(("test", "--locked", "-p", name, "--test", "mounted_store", "--", "--exact", args.case))
    suffixes = ()
else:
    command.extend(("test", "--locked", "--no-fail-fast", "-p", name))
    suffixes = (
        "model", "calculation", "mutations", "retained-insert", "retained-store", "shared-formula",
        "worksheet-source", "worksheet-authority", "vocabulary", "sparse-apply", "reference-work", "worksheet-edit",
    )
for suffix in suffixes:
    command.extend(("-p", f"{name}-{suffix}"))
if args.mode in ("model", "mounted"):
    command.append("--lib")
if args.mode == "mounted":
    for suite in (
        "mounted_store", "retained_replacement_native", "array_inverse_revision_laws", "editor_laws",
        "worksheet_overlay_laws", "rectangle_overlap_laws", "worksheet_namespace_laws", "worksheet_text_laws", "shared_formula_laws", "central_diff_owner",
        "calculation_laws", "array_calculation_laws",
    ):
        command.extend(("--test", suite))

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
environment = dict(os.environ, RUST_MIN_STACK="16777216", SEMIO_SOURCE_SNAPSHOT_FRESH="1", SEMIO_EDIT_HEALTH="off")
with (generated / (args.run_name + ".log")).open("x") as output:
    result = subprocess.run(command, cwd=artifact, env=environment, stdout=output, stderr=subprocess.STDOUT)
sys.exit(result.returncode)
