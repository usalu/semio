"""📊️ Exercise whole pinned Graph publication through the real repository launcher."""
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
repo = Path.home() / ".local/bin/repo"
candidate = Path(sys.argv[1]).resolve(strict=True)
mode = sys.argv[2]
assert mode in {"native", "paired", "baseline"}
source = Path(sys.argv[3]).resolve(strict=True) if len(sys.argv) > 3 else workspace
subject = sys.argv[4] if len(sys.argv) > 4 else "graph"
assert subject in {"graph", "project", "projects", "targets"}
reference = generated / "cs/pinned-project-f15db4d98095/repo"
volume = Path("/Volumes/semio-input-proof")
cache = Path.home() / "Library/Caches/semio/runtimes"
bun = cache / "bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
environment = dict(os.environ, SEMIO_TOOL_BUN=str(bun), SEMIO_RUNTIME_CACHE=str(cache),
    SEMIO_PROOF_NATIVE_REPO=str(candidate), SEMIO_PROOF_PINNED_GRAPH_COMPARATOR=str(reference),
    SEMIO_PROOF_RETAINED_REPO=str(generated / "inputs-public-stage/repo-build"),
    SEMIO_QUALIFICATION_SOURCE_CUT=str(source),
    SEMIO_PROOF_PROJECT_ONLY="1", SEMIO_PROOF_SHOW_CATALOGUE="1", SEMIO_PROOF_PINNED_GRAPH_KERNEL="1",
    SEMIO_PROOF_PINNED_GRAPH_GENERAL="1", SEMIO_PROOF_PINNED_GRAPH_REPORT=mode,
    SEMIO_NATIVE_STORAGE_BACKEND="directory-partition", SEMIO_TEST_SANDBOX=str(volume),
    SEMIO_PRIVATE_REPOSITORY_PARENT=str(volume / "n"), SEMIO_TEST_ARTIFACT_DIR=str(generated / "art"))
for name in ("SEMIO_PROOF_PINNED_PROJECT_COMPARATOR", "SEMIO_PROOF_PINNED_CATALOGUE_COMPARATOR",
             "SEMIO_PROOF_PINNED_GRAPH_CONTRACT_CUT"):
    environment.pop(name, None)
environment.pop("SEMIO_PROOF_PINNED_SHOW_REPORT", None)
if subject != "graph":
    environment["SEMIO_PROOF_PINNED_SHOW_REPORT"] = subject
if subject == "project":
    environment.pop("SEMIO_PROOF_SHOW_CATALOGUE", None)
test_name = "public show project renders the exact admitted selected owner" if subject == "project" else     "public show project and target catalogues use the admitted worker"
launcher = [str(repo), "--repo", str(workspace), "--lang=en"]
test = [*launcher, "tools", "exec", "--light", "bun", "--", "test", "--timeout", "150000",
        str(ticket / "verify-public-input-fixture.ts"), "-t", test_name]
sys.exit(subprocess.run([*launcher, "capacity", "run", "--memory=768", "--jobs=1", "--", *test],
                        cwd=workspace, env=environment).returncode)
