"""usage: shared-base-tests.py [<label>]...  builds and runs the tests of the shared norm base of ~/norm-frozen with the runner's layout (label norm, root, framework)."""
import json, os, re, shutil, subprocess, sys, time
RUNNER = "/private/tmp/claude-501/s/630522798485/scratchpad/run.py"
exec(open(RUNNER).read().split("\nadopted = int(")[0])
P = "semio-s-plugin-norm-"
SETS = {
    "norm": ("✏️s/🔌️plugins/📕️norm", [P + n for n in ("mechanics", "ndp", "compliance", "compliance-core", "compliance-tests", "app-surface-interaction-topology", "app-surface-outliner", "app-surface-panels", "app-surface-panels-inspection", "app-surface-visual-chrome", "app-surface-edit-rules", "app-surface-live-core", "app-surface-live-editor", "app-surface-live-editor-tests", "app-surface")]),
    "companion": ("✏️s/🔌️plugins/📕️norm", [P + "compliance-tests"]),
    "root": (".", ["semio-plugin-reactor-turn", "semio-plugin-reactor-turn-limits", "semio-os-list-delta"]),
    "framework": ("🧰️framework", ["semio-framework-job"]),
}

def build_set(label):
    folder, names = SETS[label]
    root, lock = f"{HOME}/norm-frozen/{folder}", f"{OUT}/locks/shared-{label}/Cargo.lock"
    os.makedirs(os.path.dirname(lock), exist_ok=True)
    shutil.copy(f"{root}/Cargo.lock", lock)
    side = ["-Zlockfile-path", "--config", f'resolver.lockfile-path="{lock}"']
    subprocess.run([f"{TC}/bin/cargo", "metadata", *side, "--offline", "--format-version", "1"], cwd=root, env=ENV, capture_output=True, check=True)
    meta = subprocess.run([f"{TC}/bin/cargo", "metadata", *side, "--offline", "--no-deps", "--format-version", "1"], cwd=root, env=ENV, capture_output=True, text=True, check=True)
    packages = {p["manifest_path"]: p for p in json.loads(meta.stdout)["packages"]}
    optimized = [a for name in (P + "mechanics", P + "mechanics-applied") if label == "norm" for a in ("--config", f'profile.dev.package."{name}".opt-level=2')]
    features = [] if label == "framework" else ["--features", "semio-framework-value/testkit"]
    command = ["sh", BOOKED, "3000", "2", "nice", "-n", "5", f"{TC}/bin/cargo", "test", *side, *optimized, "--no-run", "-j", "2", "--target-dir", f"{OUT}/target", "--no-fail-fast", "--locked",
        *[a for name in names for a in ("-p", name)], *features, "--message-format=json-render-diagnostics"]
    with open(f"{S}/build-{label}.json", "w") as out, open(f"{S}/build-{label}.txt", "w") as err:
        code = subprocess.run(command, cwd=root, env=ENV, stdout=out, stderr=err).returncode
    binaries = []
    for line in open(f"{S}/build-{label}.json", errors="replace"):
        if line.startswith("{"):
            message = json.loads(line)
            if message.get("reason") == "compiler-artifact" and message.get("executable") and message["profile"]["test"]:
                package = packages[message["manifest_path"]]
                binaries.append({"package": package["name"], "version": package["version"], "target": message["target"]["name"], "directory": os.path.dirname(message["manifest_path"]), "executable": message["executable"]})
    errors = [l for l in open(f"{S}/build-{label}.txt", errors="replace") if re.match(r"error(\[|:)", l)]
    say(label, "BUILT", code, "binaries", len(binaries), "errors", len(errors), "free", free_disk(), "".join(errors[:5])[:600])
    return binaries

for label in sys.argv[1:] or list(SETS):
    try:
        binaries = build_set(label)
        if binaries:
            run(label, binaries)
    except Exception as error:
        say(label, "BUILD FAILED", repr(error)[:300], getattr(error, "stderr", b"")[-800:])
say("ALL DONE")
