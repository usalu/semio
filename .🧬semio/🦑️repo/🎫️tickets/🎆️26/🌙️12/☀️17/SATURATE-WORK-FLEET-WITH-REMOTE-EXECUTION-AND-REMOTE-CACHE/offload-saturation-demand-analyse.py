"""📊️ Summarises the samples of offload-saturation-sample.sh: scheduler state per sample and hub processes by category."""
import collections, glob, json, os, re, sys

out = sys.argv[1]
print("time queued exec running/slots headroom_false platforms")
for path in sorted(glob.glob(out + "/offload-saturation-status-*.json")):
    try:
        server = json.load(open(path))["server"]
    except Exception:
        print(os.path.basename(path)[-11:-5], "unreadable")
        continue
    c, w = server["counters"], server["workers"]
    print(path[-11:-5], c["queued"], c["executing"], f'{sum(x["running"] for x in w)}/{sum(x["concurrency"] for x in w)}', sum(not x.get("headroom", True) for x in w), len(w), "|", " ; ".join(f'{p["queued"]}q/{p["workers"]}w {p["key"].replace("Arch=arm64;OSFamily=macos;", "")}' for p in server.get("platforms", [])), "|", c["completed"], c["failed"], c["offloadRejected"], c["cancelledQueued"], c["refused"])

CATEGORIES = [
    ("sample/audit", r"offload-saturation"),
    ("cargo/rustc", r"/(cargo|rustc|clippy-driver|rustdoc)( |$)|/ld( |$)|cargo-clippy"),
    ("linker/cc", r"/(clang|cc|ld64|wasm-ld|rust-lld|wasm-opt)( |$)"),
    ("fleet host/replica", r"fleet/entry|SemioFleetHost|repo replica|fleet/host"),
    ("repo MCP", r"(repo|🟦️\.ts) mcp|🔌️mcp|repo-mcp"),
    ("test runner", r"vitest|jest|bun( |.* )test |pytest|🧪️|\.test\.(ts|py)|test-file|test:file|testfile"),
    ("typecheck", r"tsc|tsgo|typecheck"),
    ("nx/bazel", r"(^|/| )(nx|bazel)( |$|/)|nx/src|bazel"),
    ("remote-execution worker/server", r"remote-execution|remote-cache"),
    ("repo CLI (other)", r"/repo( |$)|🦑️repo|🏃️process|semio-captured-loaders|/\.l/|semio/runtimes/bun"),
    ("shell search/copy", r"(^|/)(bfs|ugrep|rg|grep|find|cp|du|git)( |$)"),
    ("Claude/agents", r"Claude|claude"),
]
samples = sorted(glob.glob(out + "/offload-saturation-ps-*.txt"))
cpu, rss = collections.Counter(), collections.Counter()
for path in samples:
    for line in open(path, errors="replace"):
        f = line.split(None, 6)
        if len(f) < 7:
            continue
        command = f[6]
        name = next((n for n, p in CATEGORIES if re.search(p, command)), "other (system, apps)")
        cpu[name] += float(f[3])
        rss[name] += int(f[4]) / 1024
print(f"\nhub processes, mean of {len(samples)} samples: cores, RSS GB")
for name, value in cpu.most_common():
    print(f"{name:34s} {value / len(samples) / 100:6.2f} {rss[name] / len(samples) / 1024:6.2f}")
