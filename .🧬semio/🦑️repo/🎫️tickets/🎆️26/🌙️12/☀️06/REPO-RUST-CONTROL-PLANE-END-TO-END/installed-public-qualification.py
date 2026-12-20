"""Verify signed Repo production receipts and public activation without changing either."""
from hashlib import file_digest, sha256
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

path = Path(__file__).with_name("held-public-qualification.py")
frontend_name = "repo.exe" if os.name == "nt" else "repo"
dispatcher_name = "repo-dispatch.exe" if os.name == "nt" else "repo-dispatch"
platform = {"darwin": "darwin", "win32": "win32", "linux": "linux"}.get(sys.platform)

before = {}

def descriptor_stamp(facts):
    if not stat.S_ISREG(facts.st_mode):
        sys.exit("Installed provenance requires a regular file")
    return facts.st_dev, facts.st_ino, facts.st_size, facts.st_mtime_ns, facts.st_ctime_ns

def observe(path, record=False):
    first = descriptor_stamp(path.lstat())
    with path.open("rb") as stream:
        if descriptor_stamp(os.fstat(stream.fileno())) != first:
            sys.exit("Installed provenance changed while opening a file")
        if record:
            data = stream.read(65537)
            if len(data) > 65536:
                sys.exit("Installed provenance record exceeds its read bound")
            digest = sha256(data).hexdigest()
        else:
            data = None
            digest = file_digest(stream, "sha256").hexdigest()
        if descriptor_stamp(os.fstat(stream.fileno())) != first:
            sys.exit("Installed provenance changed while checking a file")
    if descriptor_stamp(path.lstat()) != first:
        sys.exit("Installed provenance changed while checking a path")
    return (first, digest), data

def remember(path, record=False):
    observed, data = observe(path, record)
    if path in before and before[path] != observed:
        sys.exit("Installed provenance changed during qualification")
    before[path] = observed
    if not record:
        return observed
    try:
        value = json.loads(data)
    except ValueError:
        sys.exit("Invalid release provenance record")
    if type(value) is not dict:
        sys.exit("Invalid release provenance record")
    return value

def digest_text(value):
    return isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value) is not None

def check_artifact(root, artifact, name, expected=None):
    if type(artifact) is not dict or artifact.get("name") != name or not digest_text(artifact.get("sha256")):
        sys.exit("Invalid release artifact declaration")
    if type(artifact.get("bytes")) is not int or artifact["bytes"] <= 0:
        sys.exit("Invalid release artifact extent")
    file = root / name
    facts, digest = remember(file)
    if facts[2] != artifact["bytes"] or digest != artifact["sha256"] or (expected is not None and digest != expected):
        sys.exit("Release artifact differs from its stored receipt")
    return file, digest

def read_generation(identifier, require_release):
    if not digest_text(identifier):
        sys.exit("Invalid installed generation identifier")
    root = store / "g" / identifier
    if root.resolve(strict=True) != root:
        sys.exit("Installed generation path must retain its directory identity")
    pair = remember(root / "pair.json", True)
    front = pair.get("frontend")
    if pair.get("version") != 1 or pair.get("platform") != platform or not digest_text(front):
        sys.exit("Invalid installed pair")
    release = pair.get("release")
    if release is None and not require_release:
        if sha256(chr(0).join(("semio.repo.installation.v1", platform, front)).encode()).hexdigest() != identifier:
            sys.exit("Dispatcher generation identifier differs from its pair")
        file = root / frontend_name
        if remember(file)[1] != front:
            sys.exit("Dispatcher generation frontend differs from its pair")
        return file, front, file, front
    if not digest_text(release):
        sys.exit("Installed source receipt is required")
    if sha256(chr(0).join(("semio.repo.installation.release.v1", platform, front, release)).encode()).hexdigest() != identifier:
        sys.exit("Release generation identifier differs from its pair")
    receipt_path = root / "release-source.json"
    receipt = remember(receipt_path, True)
    if before[receipt_path][1] != release or receipt.get("version") != 1:
        sys.exit("Release source receipt differs from its pair")
    binary, digest = check_artifact(root, receipt.get("binary", {}), frontend_name, front)
    if "dispatcher" not in receipt and not require_release:
        return binary, digest, binary, digest
    target, target_digest = check_artifact(root, receipt.get("dispatcher", {}), dispatcher_name)
    return binary, digest, target, target_digest

def check_provenance_records():
    if any(observe(p)[0] != snapshot for p, snapshot in before.items()):
        sys.exit("Release provenance changed during qualification")

def check_stable_binding():
    if launcher.resolve(strict=True) != stable or public.resolve(strict=True) != stable:
        sys.exit("Installed launcher selection changed during qualification")
    check_provenance_records()

def startup_meets_budget(report, budget):
    try:
        if report["version"] != 1 or report["mode"] != "installed-repeated-spawn":
            return False
        commands = report["commands"]
        if set(commands) != {"help", "version"}:
            return False
        for row in commands.values():
            if row["warmup"] != "ok" or len(row["samples"]) != 20:
                return False
            if any(sample["outcome"] != "ok" or type(sample["elapsedUs"]) is not int or sample["elapsedUs"] < 0
                   for sample in row["samples"]):
                return False
            timings = sorted(sample["elapsedUs"] for sample in row["samples"])
            if row["distribution"] != {"p50Us": timings[9], "p95Us": timings[18]} or timings[18] > budget:
                return False
        return True
    except (AttributeError, KeyError, TypeError):
        return False


def verify_machine_signatures(candidates, options):
    if sys.platform != "darwin":
        return
    relative = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🧬️schema/🔣️.json")
    sources = [arg.partition("=")[2] for arg in options if arg.startswith("--signing-policy-root=")]
    if len(sources) > 1 or (sources and not Path(sources[0]).is_absolute()):
        sys.exit("Specify one absolute --signing-policy-root")
    policy_root = Path(sources[0]) if sources else next(
        (parent for parent in path.parents if (parent / relative).is_file()), Path.cwd()
    )
    policy = remember(policy_root / relative, True)["definitions"]["Policy"]["const"]
    signing_path = Path.home().joinpath(*policy["machine"]["directory"], policy["machine"]["state"])
    signing = remember(signing_path, True)
    leaf = signing.get("sha1")
    if signing.get("version") != 2 or not isinstance(leaf, str) or re.fullmatch(r"[a-f0-9]{40}", leaf) is None:
        sys.exit("Installed machine signing identity is required")
    requirement = policy["requirement"].replace("{identifier}", policy["identifiers"]["repo"]).replace("{sha1}", leaf)
    if not requirement.startswith("designated => ") or "{" in requirement:
        sys.exit("Invalid stable signing policy")
    failed_signatures = []
    for label, candidate in candidates:
        checked = subprocess.run(
            ["/usr/bin/codesign", "--verify", "--strict", "-R=" + requirement.removeprefix("designated => "), candidate],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=20,
        )
        if checked.returncode != 0:
            failed_signatures.append(label)
            continue
        description = subprocess.run(
            ["/usr/bin/codesign", "-d", "-r-", candidate], stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=20,
        )
        designated = [
            re.sub(r'H"[0-9A-Fa-f]{40}"', lambda match: 'H"' + match[0][2:-1].lower() + '"', line)
            for line in description.stdout.decode(errors="replace").splitlines()
            if line.startswith("designated => ")
        ]
        if description.returncode != 0 or designated != [requirement]:
            failed_signatures.append(label)
    if failed_signatures:
        check_provenance_records()
        sys.exit("Machine signature requirement failed for " + ", ".join(failed_signatures))


def verify_producer(arguments):
    if len(arguments) < 2:
        sys.exit("Producer qualification requires the absolute receipt path and expected source digest")
    receipt_path = Path(arguments[0])
    source = arguments[1]
    if not receipt_path.is_absolute() or receipt_path.name != "release-source.json" or not digest_text(source):
        sys.exit("Producer qualification requires the absolute receipt path and expected source digest")
    if any(not argument.startswith("--signing-policy-root=") for argument in arguments[2:]):
        sys.exit("Unknown producer qualification option")
    receipt = remember(receipt_path, True)
    if type(receipt.get("version")) is not int or receipt["version"] != 1 or receipt.get("source") != source:
        sys.exit("Producer receipt differs from the expected source cut")
    frontend, frontend_digest = check_artifact(receipt_path.parent, receipt.get("binary", {}), frontend_name)
    dispatcher, dispatcher_digest = check_artifact(receipt_path.parent, receipt.get("dispatcher", {}), dispatcher_name)
    receipt_digest = before[receipt_path][1]
    generation = sha256(chr(0).join(("semio.repo.installation.release.v1", platform, frontend_digest, receipt_digest)).encode()).hexdigest()
    verify_machine_signatures((("release frontend", frontend), ("release dispatcher", dispatcher)), arguments[2:])
    check_provenance_records()
    print(json.dumps({"source": source, "receipt": receipt_digest, "generation": generation,
                      "frontend": frontend_digest, "releaseDispatcher": dispatcher_digest}), flush=True)


if sys.argv[1:2] == ["--producer-only"]:
    verify_producer(sys.argv[2:])
    sys.exit(0)

launcher = Path(sys.argv[1])
if not launcher.is_absolute():
    sys.exit("Qualification requires an absolute launcher path")
stable = launcher.resolve(strict=True)
layout_path = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json")
source_root = next(parent for parent in path.parents if (parent / layout_path).is_file())
layout = json.loads((source_root / layout_path).read_bytes())
if os.name == "nt":
    local = Path(os.environ["LOCALAPPDATA"])
    if not local.is_absolute():
        sys.exit("Installation requires absolute LOCALAPPDATA")
    store = local.joinpath(*layout["windowsDirectory"])
    public = store / layout["windowsPublicDirectory"] / (layout["binaryName"] + layout["windowsExecutableSuffix"])
else:
    store = Path.home().joinpath(*layout["unixReceiptDirectory"])
    public = Path.home().joinpath(*layout["unixDirectory"], layout["binaryName"])
if public.resolve(strict=True) != stable:
    sys.exit("Qualification requires the configured public launcher")
generation = sys.argv[2]
current = store / "current.json"
dispatch = store / "dispatch-native.json"
startup_probes = [argument.partition("=")[2] for argument in sys.argv[3:] if argument.startswith("--startup-probe=")]
startup_budgets = [argument.partition("=")[2] for argument in sys.argv[3:] if argument.startswith("--startup-p95-us=")]
if startup_probes or startup_budgets:
    if len(startup_probes) != 1 or len(startup_budgets) != 1 or not Path(startup_probes[0]).is_absolute():
        sys.exit("Specify an absolute --startup-probe and one positive --startup-p95-us budget")
    startup_budget = int(startup_budgets[0])
    if startup_budget < 1:
        sys.exit("Startup p95 budget must be positive")
pointer = remember(current, True)
binding = remember(dispatch, True)
if pointer.get("version") != 1 or pointer.get("mode") != "release" or pointer.get("generation") != generation:
    sys.exit("Selected release differs from the requested generation")
if binding.get("version") != 1:
    sys.exit("Invalid native dispatcher binding")
anchor = binding.get("generation")
frontend, frontend_digest, release_dispatcher, release_dispatcher_digest = read_generation(generation, True)
_, _, _, anchor_digest = read_generation(anchor, False)
if binding.get("digest") != anchor_digest or remember(stable)[1] != anchor_digest:
    sys.exit("Stable launcher differs from its dispatcher anchor")

verify_machine_signatures((("public dispatcher", stable), ("release frontend", frontend),
                           ("release dispatcher", release_dispatcher)), sys.argv[3:])

check_stable_binding()
print(json.dumps({"generation": generation, "frontend": frontend_digest, "dispatcherGeneration": anchor,
                  "dispatcher": anchor_digest, "releaseDispatcher": release_dispatcher_digest}), flush=True)
if "--provenance-only" in sys.argv[3:]:
    sys.exit(0)
spec = importlib.util.spec_from_file_location("public_qualification", path)
suite = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(suite)
with ThreadPoolExecutor(max_workers=2) as executor:
    jobs = {name: executor.submit(suite.run, stable, name) for name in suite.SUITES}
    failed = False
    for name, operation in jobs.items():
        status, diagnostic, output = operation.result()
        print(json.dumps({"suite": name, "status": status}), flush=True)
        if status:
            failed = True
            print(diagnostic[-2500:] or output[-1500:], flush=True)
if "--real-public" in sys.argv[3:]:
    status, diagnostic, output = suite.run(stable, "installed-real-public-smoke.py")
    print(json.dumps({"suite": "installed-real-public-smoke.py", "status": status}), flush=True)
    print(output.rstrip() if status == 0 else diagnostic[-2500:] or output[-1500:], flush=True)
    failed |= status != 0
if startup_probes:
    report = None
    try:
        startup = subprocess.run([startup_probes[0], stable, "20", "2000"], capture_output=True, timeout=90, check=False)
        if startup.returncode == 0:
            report = json.loads(startup.stdout)
    except (OSError, ValueError, subprocess.TimeoutExpired):
        pass
    valid = startup_meets_budget(report, startup_budget)
    print(json.dumps({"suite": "installed-startup", "status": int(not valid),
                      "p95BudgetUs": startup_budget, "observations": report}), flush=True)
    failed |= not valid
check_stable_binding()
sys.exit(int(failed))
