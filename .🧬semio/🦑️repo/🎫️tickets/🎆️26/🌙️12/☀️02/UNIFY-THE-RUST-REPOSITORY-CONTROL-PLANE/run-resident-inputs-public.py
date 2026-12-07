"""🧪 Drive the ordinary bilingual resident Inputs qualification for one frozen binary."""
import argparse
import os
from pathlib import Path
import subprocess
import sys

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("volume", type=Path)
parser.add_argument("bun", type=Path)
parser.add_argument("dependencies", type=Path)
parser.add_argument("label")
args = parser.parse_args()
ticket = Path(__file__).resolve().parent
environment = dict(os.environ, SEMIO_PROOF_NATIVE_REPO=str(args.binary.resolve(strict=True)),
                   SEMIO_PROOF_WARM_INPUTS="candidate", SEMIO_PROOF_AUTHORED_EXPECT="native",
                   SEMIO_PROOF_AUTHORED_PRECISION="absent", SEMIO_PROOF_GRAPH_REPORT_LABEL=args.label)
sys.exit(subprocess.run([sys.executable, ticket / "verify-physical-graph-suites.py", args.volume,
                         args.bun, args.dependencies, "fresh-owner"], env=environment).returncode)
