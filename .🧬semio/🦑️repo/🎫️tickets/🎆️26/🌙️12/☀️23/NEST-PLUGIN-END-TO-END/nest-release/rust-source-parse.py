"""Parse all authored Nest Rust files without expanding macros or producing artifacts."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess

parser = ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("rustc", type=Path)
args = parser.parse_args()
source = args.source.resolve(strict=True)
rustc = args.rustc.resolve(strict=True)
partitions = ("✏️s/🔌️plugins/🪺️nest", "🌎️hub/🧩️compositions/🪺️nest")
ignored = {"target", "node_modules", ".cache"}
paths = sorted(path for partition in partitions for path in (source / partition).rglob("*.rs")
               if path.is_file() and ignored.isdisjoint(path.relative_to(source).parts))
if not paths:
    parser.error("No Nest Rust sources found in the selected checkout")

def parse(path):
    result = subprocess.run(
        [rustc, "--edition=2024", "--crate-name", "nest_source_probe", "-Zparse-crate-root-only=yes", path],
        stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, timeout=15,
    )
    return path.relative_to(source), result.returncode, result.stderr

with ThreadPoolExecutor(max_workers=4) as executor:
    failures = [(path, reason) for path, code, reason in executor.map(parse, paths) if code]
for path, reason in failures:
    print(f"{path}\n{reason}")
print(f"Rust parsed {len(paths) - len(failures)} of {len(paths)} Nest source files in {source}")
raise SystemExit(bool(failures))
