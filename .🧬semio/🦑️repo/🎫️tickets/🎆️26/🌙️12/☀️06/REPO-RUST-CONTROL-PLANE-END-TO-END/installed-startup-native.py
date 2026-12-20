"""Verify the Rust startup probe and sample the installed dispatcher under pinned identity."""
from hashlib import file_digest
import json
from pathlib import Path
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
source = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process/⏱️startup/🦀️.rs"
compiler = Path(sys.argv[1]).resolve(strict=True)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
installed = "--installed" in sys.argv[2:]
launchers = [arg.partition("=")[2] for arg in sys.argv[2:] if arg.startswith("--launcher=")]
if installed:
    if len(launchers) != 1 or not Path(launchers[0]).is_absolute():
        sys.exit("--installed requires one absolute --launcher")
elif launchers:
    sys.exit("--launcher requires --installed")
qualified_budgets = [argument.partition("=")[2] for argument in sys.argv[2:] if argument.startswith("--qualify-p95-us=")]
if qualified_budgets and (not installed or len(qualified_budgets) != 1
                          or not qualified_budgets[0].isdecimal() or int(qualified_budgets[0]) < 1):
    sys.exit("A positive --qualify-p95-us budget requires --installed")
suffix = ".exe" if os.name == "nt" else ""

def identity(path):
    facts = path.stat()
    with path.open("rb") as file:
        return facts.st_dev, facts.st_ino, facts.st_size, facts.st_mtime_ns, file_digest(file, "sha256").hexdigest()

if installed:
    stable = Path(launchers[0]).resolve(strict=True)
    layout = json.loads((repo / "🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json").read_bytes())
    if os.name == "nt":
        local = Path(os.environ["LOCALAPPDATA"])
        if not local.is_absolute():
            sys.exit("Installation requires absolute LOCALAPPDATA")
        base = local.joinpath(*layout["windowsDirectory"])
        public = base / layout["windowsPublicDirectory"] / (layout["binaryName"] + layout["windowsExecutableSuffix"])
    else:
        base = Path.home().joinpath(*layout["unixReceiptDirectory"])
        public = Path.home().joinpath(*layout["unixDirectory"], layout["binaryName"])
    if public.resolve(strict=True) != stable:
        sys.exit("Sampling requires the configured public launcher")
    active = base / "current.json"
    dispatcher = base / "dispatch-native.json"
    pointer = json.loads(active.read_bytes())
    binding = json.loads(dispatcher.read_bytes())
    generation = pointer["generation"]
    anchor = binding["generation"]
    if any(len(value) != 64 or any(c not in "0123456789abcdef" for c in value) for value in (generation, anchor)):
        sys.exit("Invalid installed generation identifier")
    selected = base / "g" / generation
    anchored = base / "g" / anchor
    frontend = selected / f"repo{suffix}"
    anchor_pair = anchored / "pair.json"
    anchor_receipt = anchored / "release-source.json"
    pair = json.loads(anchor_pair.read_bytes())
    if "release" in pair:
        release = json.loads(anchor_receipt.read_bytes())
        artifact = anchored / (f"repo-dispatch{suffix}" if "dispatcher" in release else f"repo{suffix}")
        read_evidence = (anchor_receipt,)
    else:
        artifact = anchored / f"repo{suffix}"
        read_evidence = ()
    watched = (stable, active, dispatcher, frontend, selected / "pair.json", anchor_pair, artifact, *read_evidence)
    expected = {path: identity(path) for path in watched}
    selected_pair = json.loads((selected / "pair.json").read_bytes())
    if (json.loads(active.read_bytes()) != pointer or json.loads(dispatcher.read_bytes()) != binding
            or json.loads(anchor_pair.read_bytes()) != pair
            or ("release" in pair and expected[anchor_receipt][-1] != pair["release"])
            or binding["digest"] != expected[stable][-1] or binding["digest"] != expected[artifact][-1]
            or selected_pair["frontend"] != expected[frontend][-1]):
        sys.exit("Launcher and frontend must match their independent installation records")

with sqlite3.connect(":memory:") as db:
    for line in source.with_name("quantiles.tsv").read_text().splitlines():
        case, samples, p50, p95 = line.split("\t")
        values = [int(value) for value in samples.split(",") if value]
        expected_ranks = tuple(int(value) if value else None for value in (p50, p95))
        result = db.execute("""
            with ordered as (
                select value, row_number() over (order by value) as rank,
                       count(*) over () as size from json_each(?)
            )
            select max(case when rank = (size + 1) / 2 then value end),
                   max(case when rank = (95 * size + 99) / 100 then value end)
            from ordered
        """, (json.dumps(values),)).fetchone()
        assert result == expected_ranks, (case, result)
print("SQLite verified five startup quantile vectors.", flush=True)

with tempfile.TemporaryDirectory(prefix="sp-", dir=generated) as work:
    private = Path(work)
    law = private / f"law{suffix}"
    flags = [str(compiler), "--crate-name=installed_startup_probe", "--edition=2021", str(source)]
    subprocess.run([*flags, "--test", "-o", law], cwd=repo, check=True, timeout=30)
    subprocess.run([law], cwd=repo, check=True, timeout=15)
    probe = private / f"probe{suffix}"
    subprocess.run([*flags, "-O", "-o", probe], cwd=repo, check=True, timeout=30)
    refused = subprocess.run([probe, probe, "1", "2000"], cwd=repo, capture_output=True, check=False, timeout=9)
    assert refused.returncode == 1, refused.stderr
    refused_report = json.loads(refused.stdout)
    assert all(row == {"warmup": "nonzero", "samples": [], "distribution": None} for row in refused_report["commands"].values())
    delayed = private / f"delayed{suffix}"
    subprocess.run([compiler, "--crate-name=startup_timeout_fixture", "--edition=2021", "-", "-o", delayed],
                   input=b"fn main() { std::thread::sleep(std::time::Duration::from_secs(2)); }",
                   cwd=repo, check=True, timeout=30)
    expired = subprocess.run([probe, delayed, "1", "25"], cwd=repo, capture_output=True, check=False, timeout=3)
    assert expired.returncode == 1, expired.stderr
    expired_report = json.loads(expired.stdout)
    assert all(row == {"warmup": "timeout", "samples": [], "distribution": None} for row in expired_report["commands"].values())
    print("Native startup probe refused nonzero and timed-out warmups.", flush=True)
    if not installed:
        sys.exit(0)
    result = subprocess.run([probe, stable, "20", "2000"], cwd=repo, capture_output=True, check=False, timeout=90)
    changed = [path for path in watched if identity(path) != expected[path]]
    if public.resolve(strict=True) != stable:
        sys.exit("Public launcher changed during sampling")
    if changed:
        sys.exit(f"Installed identity changed during sampling: {', '.join(map(str, changed))}")
    assert result.returncode == 0, (result.stderr, result.stdout)
    report = json.loads(result.stdout)
    assert report["version"] == 1 and report["mode"] == "installed-repeated-spawn"
    assert set(report["commands"]) == {"help", "version"}
    for row in report["commands"].values():
        assert row["warmup"] == "ok" and len(row["samples"]) == 20
        assert all(sample["outcome"] == "ok" for sample in row["samples"])
        values = sorted(sample["elapsedUs"] for sample in row["samples"])
        assert row["distribution"] == {"p50Us": values[9], "p95Us": values[18]}
    print(json.dumps({"generation": generation, "dispatcherGeneration": anchor, "dispatcher": expected[stable][-1], "frontend": expected[frontend][-1], **report}))
    if qualified_budgets:
        qualifier = ticket / "installed-public-qualification.py"
        observed = subprocess.run([sys.executable, qualifier, stable, generation, f"--startup-probe={probe}",
                                   f"--startup-p95-us={qualified_budgets[0]}"], cwd=repo, check=False, timeout=600)
        sys.exit(observed.returncode)
