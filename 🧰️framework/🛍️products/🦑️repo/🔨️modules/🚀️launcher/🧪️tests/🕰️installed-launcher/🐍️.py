"""🕰️ Pre-landing check: a launcher built before a change still accepts the changed tree.

Usage: python3 -I 🐍️.py <candidate checkout> [--launcher <path>]...

Without --launcher it takes the launchers installed for this account: the retained seed and the active native
generation. Every launcher runs as a copy, with a temporary HOME and fleet entry directory, against a minimal copy of
the candidate checkout. A seed is built for one checkout; for it the runtime authority of the candidate registry must
equal the one of that checkout, and it then starts both scripts there. On macOS the run cannot reach the network and
cannot write below the real home. Exit code 0 means accepted, 1 refused, 3 means that no installed launcher was found.
"""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

MODULE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher"
REGISTRY = MODULE + "/🗂️registry/🔣️.json"
WINDOWS = os.name == "nt"
EXECUTABLE = "repo.exe" if WINDOWS else "repo"
TIMEOUT = 120


def installed():
    """📍️ The launchers installed for this account."""
    home = os.path.expanduser("~")
    data = os.environ.get("LOCALAPPDATA") if WINDOWS else os.environ.get("XDG_DATA_HOME") or os.path.join(home, ".local", "share")
    if not data:
        return []
    found = [os.path.join(data, "semio", "launcher", "bin", EXECUTABLE)]
    store = os.path.join(data, "semio", "repo")
    try:
        with open(os.path.join(store, "current.json"), encoding="utf-8") as source:
            found.append(os.path.join(store, "g", json.load(source)["generation"], EXECUTABLE))
    except (OSError, ValueError, KeyError):
        pass
    return [path for path in found if os.path.isfile(path)]


def read_registry(root):
    """📖️ The registry bytes of one checkout and their document."""
    with open(os.path.join(root, REGISTRY), "rb") as source:
        raw = source.read()
    return raw, json.loads(raw)


def authority(document):
    """🔐️ The registry slice a seed is built for, in one canonical spelling."""
    slice_ = [document["contract"], document["implementation"]["entries"], document["runtimes"], document["selected"]]
    return json.dumps(slice_, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def checkout(candidate, target):
    """🌱️ Copies the launcher module of the candidate and the files its registry names into an otherwise empty checkout."""
    _, document = read_registry(candidate)
    shutil.copytree(os.path.join(candidate, MODULE), os.path.join(target, MODULE), ignore=shutil.ignore_patterns("node_modules", "__pycache__", ".DS_Store"))
    named = ["📋️project.json", document["language"]["protocol"], document["routing"]["catalogue"], document["restart"]["policy"], document["implementation"]["version"]["file"]]
    named += [entry["script"] for entry in document["implementation"]["entries"].values()]
    for relative in named:
        destination = os.path.join(target, relative)
        os.makedirs(os.path.dirname(destination), exist_ok=True)
        shutil.copyfile(os.path.join(candidate, relative), destination)
    with open(os.path.join(target, "package.json"), "w", encoding="utf-8") as manifest:
        json.dump({"name": "installed-launcher-check", "private": True, "workspaces": []}, manifest)


def seed_cache(document, store):
    """🧰️ Copies an already provisioned pinned runtime into the temporary runtime cache, so that nothing is downloaded."""
    home = os.path.expanduser("~")
    if WINDOWS:
        base = os.environ.get("LOCALAPPDATA", "")
    elif sys.platform == "darwin":
        base = os.path.join(home, "Library", "Caches")
    else:
        base = os.environ.get("XDG_CACHE_HOME") or os.path.join(home, ".cache")
    real = os.environ.get(document["cache"]["environment"]) or os.path.join(base, *document["cache"]["user"])
    for name, runtime in document["runtimes"].items():
        for distribution in runtime["distributions"]:
            source = os.path.join(real, name, distribution["sha256"])
            if os.path.isdir(source):
                shutil.copytree(source, os.path.join(store, name, distribution["sha256"]))


class Sandbox:
    """🏖️ The temporary account one launcher runs in."""

    def __init__(self, directory, document):
        self.home = os.path.join(directory, "home")
        self.fleet = os.path.join(directory, "fleet")
        self.work = os.path.join(directory, "work")
        self.state = os.path.join(directory, "state")
        self.store = os.path.join(directory, "runtimes")
        for path in (self.home, self.fleet, self.work, self.state, self.store):
            os.makedirs(path)
        self.boot = os.path.join(self.fleet, "boot.mjs")
        self.task = os.path.join(self.work, "task.mjs")
        for script, word in ((self.boot, "boot-started"), (self.task, "task-started")):
            with open(script, "w", encoding="utf-8") as target:
                target.write(f'console.log("{word}");\n')
        seed_cache(document, self.store)

    def run(self, launcher, root, arguments):
        """🏃️ One start of a launcher in a checkout; answers the exit code and everything it printed."""
        environment = {name: os.environ[name] for name in ("PATH", "SystemRoot", "TEMP", "TMP", "TMPDIR") if name in os.environ}
        environment.update(HOME=self.home, USERPROFILE=self.home, LOCALAPPDATA=os.path.join(self.home, "local"), SEMIO_LANGUAGE="en", SEMIO_WORKSPACE_ROOT=root, SEMIO_FLEET_ENTRY_DIR=self.fleet, SEMIO_MACHINE_STATE_DIRECTORY=self.state, SEMIO_RUNTIME_CACHE=self.store, SEMIO_RUNTIME_MIRROR="http://127.0.0.1:9", BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
        command = [launcher, *arguments]
        if sys.platform == "darwin" and os.path.exists("/usr/bin/sandbox-exec"):
            real = os.path.realpath(os.path.expanduser("~"))
            command = ["/usr/bin/sandbox-exec", "-p", f'(version 1)(allow default)(deny network-outbound (remote ip))(deny file-write* (subpath "{real}"))', *command]
        done = subprocess.run(command, cwd=root, env=environment, capture_output=True, text=True, timeout=TIMEOUT)
        return done.returncode, done.stdout + done.stderr


def check(original, candidate, directory):
    """⚖️ Judges one launcher; answers the list of findings, each a triple of accepted, label and detail."""
    raw, document = read_registry(candidate)
    launcher = os.path.join(directory, EXECUTABLE)
    shutil.copy2(original, launcher)
    sandbox = Sandbox(directory, document)
    tree = os.path.join(directory, "checkout")
    checkout(candidate, tree)
    tree = os.path.realpath(tree)
    findings = []
    code, output = sandbox.run(launcher, tree, ["--version"])
    seed = re.search(r", seed, runtime .*, root (.+)", output)
    if not seed:
        findings.append((code == 0 and "(contract " in output, "--version in the candidate", output))
        for script, word in ((sandbox.boot, "boot-started"), (sandbox.task, "task-started")):
            code, output = sandbox.run(launcher, tree, [script])
            forwarded = code == 2 and "Repository build backend unavailable" in output
            label = f"{os.path.basename(script)} in the candidate" + (" (registry accepted, handed to the retained launcher)" if forwarded else "")
            findings.append((forwarded or (code == 0 and word in output), label, output))
        return findings
    bound = os.path.realpath(seed.group(1).strip())
    live_raw, live = read_registry(bound)
    findings.append((authority(document) == authority(live), "seed: runtime authority of the candidate equals the one of its checkout", bound))
    proof = json.dumps({"root": bound, "sha256": hashlib.sha256(live_raw).hexdigest()}, ensure_ascii=False, separators=(",", ":"))
    for script, word in ((sandbox.boot, "boot-started"), (sandbox.task, "task-started")):
        for binding, name in (([], ""), (["--semio-repo-registry-handoff=" + proof], " with registry handoff")):
            code, output = sandbox.run(launcher, bound, [*binding, script])
            findings.append((code == 0 and word in output, f"seed: {os.path.basename(script)}{name}", output))
    return findings


def main(arguments):
    """🚪️ Runs the check over every launcher."""
    launchers, rest = [], []
    words = iter(arguments)
    for word in words:
        if word == "--launcher":
            launchers.append(next(words))
        else:
            rest.append(word)
    if len(rest) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    candidate = os.path.realpath(rest[0])
    launchers = launchers or installed()
    if not launchers:
        print("No installed launcher found / Kein installierter Launcher gefunden")
        return 3
    refused = 0
    for original in launchers:
        with open(original, "rb") as source:
            digest = hashlib.sha256(source.read()).hexdigest()
        print(f"launcher {original} sha256 {digest[:12]}, {os.path.getsize(original)} bytes")
        with tempfile.TemporaryDirectory(prefix="il-") as directory:
            for accepted, label, detail in check(original, candidate, os.path.realpath(directory)):
                refused += not accepted
                print(f"  {'accepted' if accepted else 'REFUSED'}: {label}")
                if not accepted:
                    print("    " + detail.strip().replace("\n", "\n    "))
    print("accepted / angenommen" if not refused else f"refused / abgelehnt: {refused}")
    return 1 if refused else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
