#!/usr/bin/env python3
"""🧪️ Applies the patches of this folder in their order to copies of the live files, then lets turn 6 wire itself: python3 -I order-check.py <scratch with tree/> <repository> <ticket> [--cut]

--cut writes 5a-grant-shape.patch first: turn 6's own edits of the grant that slices 5 and 6 build on."""
import difflib, os, shutil, subprocess, sys

S, R, T = sys.argv[1:4]
A, N = S + "/live-apply", T + "/ports/native-execution"
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
B = M + "📚️library/🏗️build/"
GRANT = [B + "🗂️queries/direct_grant.rs", B + "🗂️queries/current_plan.rs", B + "🗂️queries/🧪️tests/direct-grant.rs"]
WIRED = GRANT + [B + "🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs", B + "🔬️test-file/🏃️run/🦀️cargo-phases/counts.rs", B + "🔬️test-file/🧬️schema/🔣️.json", M + "⌨️cli/🧭️repo-cli/🦀️.rs", B + "⚙️operations/🔣️catalog.json"]
ORDER = ["0-options-env", "0b-link-outputs", "1-cases", "2-engine-cache", "3-engine-run", "4-products-writer", "5a-grant-shape", "5-run", "6-many", "6b-default-parallel", "9-native-attach"]


def text(path):
    return open(path, encoding="utf-8", newline="").read()


def bring(files):
    for file in files:
        if os.path.isfile(f"{R}/{file}"):
            os.makedirs(os.path.dirname(f"{A}/{file}"), exist_ok=True)
            shutil.copyfile(f"{R}/{file}", f"{A}/{file}")


def wire():
    os.makedirs(A + "/w", exist_ok=True)
    shutil.copyfile(T + "/ports/test-file-native/wire.py", A + "/w/wire.py")
    run = subprocess.run([sys.executable, "-I", A + "/w/wire.py"], capture_output=True, text=True)
    print("turn 6 wiring:", run.returncode, run.stdout.strip(), run.stderr.strip()[:900])


assert not os.path.exists(A), A
if "--cut" in sys.argv:
    bring(WIRED)
    wire()
    rows = [line for file in GRANT for line in difflib.unified_diff(text(f"{R}/{file}").splitlines(True), text(f"{A}/{file}").splitlines(True), "a/" + file, "b/" + file)]
    open(N + "/5a-grant-shape.patch", "w", encoding="utf-8", newline="").write("".join(rows))
    shutil.rmtree(A)
mine = {line[6:].split("\t")[0].rstrip("\n") for name in ORDER for line in text(f"{N}/{name}.patch").split("\n") if line.startswith("+++ b/")}
bring(mine | set(WIRED))
for name in ORDER:
    run = subprocess.run(["patch", "-p1", "-f", "--no-backup-if-mismatch"], cwd=A, input=text(f"{N}/{name}.patch"), capture_output=True, text=True)
    print(name, "rc", run.returncode, [line[-150:] for line in run.stdout.split("\n") if line and not line.startswith("patching")][:8])
print("differs from the copy:", [file[-90:] for file in sorted(mine) if not os.path.exists(f"{S}/tree/{file}") or text(f"{A}/{file}") != text(f"{S}/tree/{file}")])
wire()
shutil.rmtree(A)
