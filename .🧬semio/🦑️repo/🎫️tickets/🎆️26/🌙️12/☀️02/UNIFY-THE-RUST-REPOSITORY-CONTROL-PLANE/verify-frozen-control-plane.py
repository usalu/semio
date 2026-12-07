"""Verify the frozen public binary after releasing the compiler reservation."""
from concurrent.futures import ThreadPoolExecutor
from release_subject import identify
from planner_workspace import CUT, SCRATCH, SUBJECT
import json
from hashlib import file_digest
import shutil
import tempfile
from pathlib import Path
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = Path(sys.argv[3]).resolve() if len(sys.argv)>3 else next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
binary = Path(sys.argv[1]).absolute()
binary = binary.resolve()
subject = identify(binary)
digest = subject["binaryDigest"]
environment = dict(os.environ)
if len(sys.argv)>2:
    cut=Path(sys.argv[2]).resolve()
    provenance=json.loads((cut / ".snapshot.json").read_bytes())
    if provenance["digest"]!=subject["sourceDigest"] or Path(provenance["origin"])!=root:
        raise ValueError("The candidate source cut must match its release receipt and original checkout")
    environment.update({CUT:str(cut),SUBJECT:str(binary),SCRATCH:str(Path(os.environ.get(SCRATCH) or os.environ.get("SEMIO_TEST_ARTIFACT_DIR") or tempfile.gettempdir()).resolve(strict=True))})
versions = generated / "control-case-release"
if binary.is_relative_to(versions):
    assert binary.parent.name == digest
name = "repo.exe" if os.name == "nt" else "repo"
references = {
    "mixed": "c6fe1a5681be3db8d6e402cc437f5d556b25e1b53d60d1fe3a91fc5dbf8d7251",
    "table": "779cc37d468c3359ac3c0f3fdccf0232720c6e0ac7423938e08e1d908e904e3c",
    "args": "dd6eb86d4481fe8aed078015e2fb7f9960b46bd45267de348404ee37ea9b3633",
    "affected": "b39d1addab2d8c8add5c0ca7019f790252cf6ca8d49b7fa04a9a9d769fc5626a",
    "execution": "1c738a9693b5b8a0d7846d68475e8c36c3a36879491379657ee4c0f7230576ea",
}
backend_name = "repo-build.exe" if os.name == "nt" else "repo-build"
backend = generated / "inputs-public-stage" / backend_name
backend_digest = "ada385d1b5b45e449ca98b2641ca404c6fa833580dbedb1727ac89b9ca3fa837"
def verified_copy(source, destination, expected):
    shutil.copy2(source, destination)
    with destination.open("rb") as stream:
        if file_digest(stream, "sha256").hexdigest() != expected:
            raise ValueError(f"Unverified reference executable {source}")
retained = environment.get("SEMIO_QUALIFICATION_RETAINED_REPO")
activation = environment.get("SEMIO_QUALIFICATION_RETAINED_POINTER")
if bool(retained) != bool(activation):
    raise ValueError("A retained public command requires its installed release pointer")

def retained_identity(entry, pointer):
    pointer_bytes = pointer.read_bytes()
    selected = json.loads(pointer_bytes)
    generation = selected["generation"]
    if selected["mode"] != "release" or len(generation) != 64 or not all(c in "0123456789abcdef" for c in generation):
        raise ValueError("An exact installed release generation is required for the retained oracle")
    actor = pointer.parent / "g" / generation / name
    digest = identify(actor)
    if not digest["receiptDigest"] or digest["binaryDigest"] == subject["binaryDigest"]:
        raise ValueError("An independently installed retained oracle is required")
    with entry.open("rb") as stream:
        dispatcher = file_digest(stream, "sha256").hexdigest()
    if pointer.read_bytes() != pointer_bytes:
        raise ValueError("Installed retained oracle changed during observation")
    return {**digest, "generation": generation, "dispatcher": dispatcher, "entry": str(entry)}

oracle_workspace = None
if retained:
    oracle = Path(retained).resolve(strict=True)
    pointer = Path(activation).resolve(strict=True)
    retained_before = retained_identity(oracle, pointer)
    environment["SEMIO_QUALIFICATION_RETAINED_REPO"] = str(oracle)
    oracles = dict.fromkeys(references, oracle)
else:
    oracle_workspace = tempfile.TemporaryDirectory(dir=generated,prefix="ref-")
    oracles = {}
    for key, revision in references.items():
        directory = Path(oracle_workspace.name) / key
        directory.mkdir()
        verified_copy(versions / revision / name, directory / name, revision)
        verified_copy(backend, directory / backend_name, backend_digest)
        oracles[key] = directory / name

checks = [
    ("affected", "verify-native-affected-plan.py", "affected"),
    ("plan-arguments", "verify-native-plan-arguments.py", "args"),
    ("path-refusals", "verify-native-path-refusals.py", "mixed"),
    ("import-plan", "verify-native-import-plan.py", "mixed"),
    ("table-plan", "verify-native-table-plan.py", "table"),
    ("members", "verify-affected-member.py", "affected"),
    ("path-components", "verify-native-path-components.py", None),
    ("test-selection", "verify-test-selection.py", None),
    ("test-alias", "verify-affected-alias.py", "execution"),
    ("empty-execution", "verify-empty-affected-execution.py", "execution"),
    ("execution-arguments", "verify-native-plan-arguments.py", "execution"),
]
logs = generated / "public-plan-checks" / digest
logs.mkdir(parents=True, exist_ok=True)
logs = Path(tempfile.mkdtemp(dir=logs, prefix="run-"))
print(logs, flush=True)

def verify(row):
    label, script, previous = row
    args = [sys.executable, ticket / script]
    if label == "execution-arguments":
        args.append("--execution")
    args.append(binary)
    if previous:
        args.append(oracles[previous])
    with (logs / (label + ".log")).open("wb") as stream:
        code = subprocess.run(args, cwd=root, env=environment, stdout=stream, stderr=subprocess.STDOUT).returncode
    print(label, code, flush=True)
    return code

with ThreadPoolExecutor(max_workers=2) as pool:
    statuses = list(pool.map(verify, checks))
final_subject = identify(binary)
if oracle_workspace:
    oracle_workspace.cleanup()
reference_evidence = {"references": references, "referenceBackend": backend_digest}
if retained:
    retained_after = retained_identity(oracle, pointer)
    if retained_before != retained_after:
        raise ValueError("Installed retained oracle changed during the planner checks")
    reference_evidence = {"retainedOracle": retained_before, "finalRetainedOracle": retained_after}
result = {**reference_evidence, "candidate": str(binary), "subject": subject, "finalSubject": final_subject,
          "checks": {row[0]: {"exit": status} for row,status in zip(checks,statuses)}}
(logs / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
sys.exit(int(subject != final_subject or any(statuses)))
