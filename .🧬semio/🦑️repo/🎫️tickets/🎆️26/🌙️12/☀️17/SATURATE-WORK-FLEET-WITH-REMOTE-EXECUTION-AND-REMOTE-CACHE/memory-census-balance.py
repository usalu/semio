"""🧮️ Turns census outputs of memory-census.test.ts into one memory balance per machine.

Usage: python3 -I memory-census-balance.py [--list] <census.txt>..."""
import json
import re
import sys


def unvis(text):
    out, i = bytearray(), 0
    while i < len(text):
        if text.startswith("M-", i) and i + 2 < len(text):
            out.append(0x80 | ord(text[i + 2])); i += 3
        elif text.startswith("M^", i) and i + 2 < len(text):
            out.append(0x80 | (ord(text[i + 2]) ^ 0x40) & 0x7F); i += 3
        else:
            out += text[i].encode(); i += 1
    return out.decode("utf-8", "replace")


def megabytes(text):
    m = re.match(r"([\d.]+)([BKMG]?)", text)
    return float(m[1]) * {"B": 1 / 1048576, "K": 1 / 1024, "M": 1, "G": 1024, "": 1 / 1048576}[m[2]]


def seconds(text):
    days, _, clock = text.rpartition("-")
    total = 0
    for part in clock.split(":"):
        total = total * 60 + int(part)
    return total + int(days or 0) * 86400


def read(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    vm = {m[1].strip('"'): int(m[2]) for m in re.finditer(r'^"?([A-Za-z][^:\n]*?)"?:\s+(\d+)\.$', text.split("@@VMSTAT")[1].split("@@PRESSURE")[0], re.M)}
    page = 16384
    pages = {name: value * page / 1048576 for name, value in vm.items()}
    own = int(re.search(r"@@SELF (\d+)", text)[1])
    facts = {"vm": pages, "free": int(re.search(r"free percentage: (\d+)%", text)[1]), "swap": float(re.search(r"used = ([\d.]+)M", text)[1]),
             "images": len(re.findall(r"^image-path", text, re.M)), "at": re.search(r"@@SELF \d+ \d+ (\d+)", text)[1]}
    rows = {}
    for line in text.split("@@PROC\n")[1].split("@@END")[0].splitlines():
        cells = line.split("\t")
        if len(cells) != 8 or not cells[0].isdigit():
            continue
        pid, parent, uid, mem, compressed, rss, elapsed, command = cells
        rows[int(pid)] = {"pid": int(pid), "parent": int(parent or 0), "uid": int(uid or 0), "mem": megabytes(mem), "cmprs": megabytes(compressed),
                          "rss": int(rss or 0) / 1024, "elapsed": seconds(elapsed) if elapsed else 0, "command": unvis(command)}
    return facts, rows, own


def chain(rows, pid):
    seen = []
    while pid in rows and pid not in seen and pid > 1:
        seen.append(pid)
        pid = rows[pid]["parent"]
    return [rows[p] for p in seen]


def measurement(rows, own):
    roots = [p for p in chain(rows, own) if p["elapsed"] <= 180]
    root = roots[-1]["pid"] if roots else own
    return {pid for pid in rows if any(p["pid"] == root for p in chain(rows, pid))}


def role(rows, p, roles):
    for q in chain(rows, p["pid"]):
        if q["pid"] in roles:
            return roles[q["pid"]]
    c, up = p["command"], " ".join(q["command"] for q in chain(rows, p["pid"])[1:])
    if " replica run" in c:
        return "replica daemon"
    if re.search(r"remote-execution/🛰️sidecar/🟦️\.ts (\w+)", c):
        return "sidecar " + re.search(r"🟦️\.ts (\w+)", c)[1]
    if "host-capacity/🛡️warden" in c:
        return "warden"
    if "dev mcp stdio" in c:
        return "MCP gateway (bun)"
    if "os-mcp" in c or re.search(r"/repo mcp\b", c) or "semio-os-mcp" in c:
        return "native MCP servers (repo mcp, os-mcp)"
    if "claude.app/Contents/MacOS/claude" in c or re.search(r"(^|/)(claude|codex)( |$)", c):
        return "agent sessions (claude, codex)"
    if "/Claude.app/" in c or "/Codex.app/" in c or "/ChatGPT.app/" in c:
        return "Claude/Codex desktop app"
    if "compile-health" in c or "compile-health" in up:
        return "compile-health"
    if "diskimages" in c or "hdiejectd" in c:
        return "disk image helpers"
    if re.search(r"fsmonitor", c):
        return "git fsmonitor"
    if "bun" in c.split(" ")[0] and ("semio" in c or "/.l/" in c or "/tmp/r4/" in c or "📜️script.ts" in c) and "fleet/entry/boot" not in c and "mesh/mesh" not in c:
        return "our bun jobs (tool runs, loaders, playground)"
    if "repo dashboard" in c:
        return "repo dashboard daemon"
    if re.search(r"firefox|Safari|Chrome|Cursor\.app|/Applications/", c) and "CommandLineTools" not in c:
        return "browsers and other apps"
    if "/Claude.app/" in up:
        return "started from the desktop app (git, shells)"
    if "unit-cache" in c or "fleet-upload" in c:
        return "unit-cache uploaders"
    if "semio" in c or "/.l/" in c or "/tmp/r4/" in c or "repo replica" in up or "semio" in up:
        if re.search(r"bun", c.split(" ")[0]):
            if "fleet/entry/boot" in c or "mesh/mesh" in c or "worker-status" in c.lower() or "WorkerStatus" in c:
                return "fleet boot, mesh, worker-status"
            return "other our bun (loaders, playground, scripts)"
        return "other our processes (cargo, rustc, git, repo)"
    if p["uid"] >= 500 and re.match(r"(/Library/Developer|.*git|.*zsh|.*ssh)", c):
        return "other user processes"
    return "macOS processes and user agents"


for path in [a for a in sys.argv[1:] if not a.startswith("--")]:
    facts, rows, own = read(path)
    try:
        listed = json.load(open(path.replace(".census.txt", ".sidecars.json"), encoding="utf-8"))["roles"]
    except (OSError, ValueError, KeyError):
        listed = []
    try:
        warden = json.load(open(path.replace(".census.txt", ".memory.json"), encoding="utf-8"))["pid"]
    except (OSError, ValueError, KeyError):
        warden = None
    roles = {r["pid"]: f'sidecar {r["name"]} (tree)' for r in listed if r.get("pid")}
    if warden in rows:
        roles[warden] = "warden"
    probe = measurement(rows, own)
    groups = {}
    for p in rows.values():
        if p["pid"] == 0:
            continue
        name = "this measurement (not idle load)" if p["pid"] in probe else role(rows, p, roles)
        g = groups.setdefault(name, [0, 0.0, 0.0, 0.0])
        g[0] += 1; g[1] += p["mem"]; g[2] += p["mem"] - min(p["cmprs"], p["mem"]); g[3] += p["rss"]
        if "--list" in sys.argv and p["mem"] >= 60:
            print(f'{name[:22]:22} {p["pid"]:6} {p["mem"]:6.0f} {p["cmprs"]:6.0f} {p["elapsed"]:7} {p["command"][-150:]}')
    vm = facts["vm"]
    in_ram = sum(g[2] for g in groups.values())
    other = 16384 - vm["Pages wired down"] - vm["Pages occupied by compressor"] - vm["File-backed pages"] - vm["Pages free"] - in_ram
    print(path, "| processes", len(rows), "| images", facts["images"], "| swap used", facts["swap"], "| memory_pressure free", facts["free"], "% =", round(facts["free"] * 163.84), "MB")
    print("  role | n | footprint | uncompressed part | rss")
    for name, g in sorted(groups.items(), key=lambda item: -item[1][1]):
        print(f"  {name} | {g[0]} | {g[1]:.0f} | {g[2]:.0f} | {g[3]:.0f}")
    for label, value in (("wired", vm["Pages wired down"]), ("compressor", vm["Pages occupied by compressor"]), ("file-backed", vm["File-backed pages"]), ("free", vm["Pages free"]), ("remainder", other)):
        print(f"  {label} | {value:.0f}")
    print("  anonymous", round(vm["Anonymous pages"]), "stored in compressor", round(vm["Pages stored in compressor"]), "speculative", round(vm["Pages speculative"]), "inactive", round(vm["Pages inactive"]), "purgeable", round(vm["Pages purgeable"]))
    records = vm["Pages free"] + max(vm["Pages inactive"] + vm["Pages speculative"], vm["File-backed pages"] + vm["Pages purgeable"])
    print("  records' available from this vm_stat", round(records))
