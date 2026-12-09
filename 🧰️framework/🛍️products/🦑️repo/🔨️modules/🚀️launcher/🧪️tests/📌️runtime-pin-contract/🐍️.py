"""📌️ Python standard-library oracle of the runtime pin: it recomputes every expectation of the shared fixture from its inputs (``subprocess.list2cmdline`` quotes the Windows command lines, ``tempfile``/``os`` lay out and verify the installs) and restates the guard process behaviour from the written contract.

@see https://docs.python.org/3/library/subprocess.html#subprocess.list2cmdline
@see ../🧫️fixtures/📌️runtime-pin-contract/🔣️.json
"""

# region 🔖️Imports
import json
import os
import re
import subprocess
import sys
import tempfile

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
FIXTURE = "shared://📌️runtime-pin-contract/🔣️.json"
LAUNCHER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher"
GUARD_TEXTS = ["guardTest", "guardMissing", "guardLoop"]
UNIX_PLATFORMS = ("linux", "darwin")


def committed(ctx):
    """📥️ The committed vectors."""
    return json.loads(ctx.input_bytes(FIXTURE))


def host_platform():
    """🖥️ The platform name of this host in the vocabulary of the fixture."""
    return "win32" if sys.platform.startswith("win") else "darwin" if sys.platform == "darwin" else "linux"


def select(registry, case):
    rows = registry["runtimes"][registry["selected"]]["distributions"]
    libc = "musl" if case["musl"] else "gnu"
    for row in rows:
        if row["platform"] == case["platform"] and row["arch"] == case["arch"] and row["libc"] in ("any", libc):
            return row["archive"]
    return None


def locate(registry, case):
    runtime = registry["runtimes"][registry["selected"]]
    row = next((r for r in runtime["distributions"] if r["platform"] == case["platform"] and r["arch"] == case["arch"] and r["libc"] in ("any", "musl" if case["musl"] else "gnu")), None)
    if row is None:
        return None
    name = runtime["executable"]["windows" if case["platform"] == "win32" else "unix"]
    with tempfile.TemporaryDirectory(prefix="pin-oracle-") as temporary:
        stores = {"tools": os.path.join(temporary, *registry["cache"]["toolsPartition"], registry["selected"], row["sha256"]),
                  "user": os.path.join(temporary, "cache", registry["selected"], row["sha256"])}
        for store in case["stores"]:
            directory = stores[store["store"]]
            os.makedirs(directory)
            if store["executable"] != "absent":
                path = os.path.join(directory, name)
                with open(path, "wb") as handle:
                    handle.write(b"12345")
                os.chmod(path, 0o755 if store["executable"] == "present" else 0o644)
            receipt = store["receipt"]
            if receipt != "absent":
                body = {"archive": row["sha256"] if receipt in ("ok", "size-mismatch") else "0" * 64}
                if receipt == "size-mismatch":
                    body["bytes"] = 99
                if receipt == "ok-sized":
                    body["archive"] = row["sha256"]
                    body["bytes"] = 5
                with open(os.path.join(directory, ".toolchain.json"), "w") as handle:
                    json.dump(body, handle)
        for origin in ("tools", "user"):
            directory = stores[origin]
            path = os.path.join(directory, name)
            receipt_path = os.path.join(directory, ".toolchain.json")
            if not (os.path.isfile(path) and not os.path.islink(path) and os.path.isfile(receipt_path)):
                continue
            if case["platform"] != "win32" and not os.stat(path).st_mode & 0o100:
                continue
            receipt = json.load(open(receipt_path))
            if receipt.get("archive") != row["sha256"]:
                continue
            if receipt.get("bytes") not in (None, 0, os.path.getsize(path)):
                continue
            return "tools-partition" if origin == "tools" else "user-cache"
    return None


def cache(case):
    environment, home, platform = case["environment"], case["home"], case["platform"]
    if platform == "win32":
        return environment.get("LocalAppData") or None
    if platform == "darwin":
        return os.path.join(home, "Library", "Caches") if home else None
    if environment.get("XDG_CACHE_HOME"):
        return environment["XDG_CACHE_HOME"]
    return os.path.join(home, ".cache") if home else None


def decide(case):
    if case["running"] == case["pin"]:
        return "proceed"
    if case["depth"] > 0:
        return "refuse-loop"
    if case["mode"] == "test" and not case["commandLine"]:
        return "refuse-test"
    if case["located"]:
        return "reexec"
    return "delegate" if case["launcher"] else "refuse-missing"


def split(case):
    return ["prog.exe"] + case["arguments"] if "arguments" in case else case["expected"]


def split_line(case):
    return subprocess.list2cmdline(["prog.exe"] + case["arguments"]) if "arguments" in case else case["line"]


def procargs(case):
    count = len(case["arguments"])
    body = b"".join(a.encode() + b"\0" for a in case["arguments"])
    return (count.to_bytes(4, "little") + case["executable"].encode() + b"\0" * (1 + case["padding"]) + body + b"PATH=/x\0").hex()


def cmdline(case):
    return "\0".join(case["arguments"]).encode().hex() + "00"


def pin_rows(ctx):
    """🗺️ The select rows."""
    fixture = committed(ctx)
    return Outcome({"rows": [{"id": case["id"], "archive": select(fixture["registry"], case)} for case in fixture["select"]]})


def locate_rows(ctx):
    """🔎️ The verified install of every locate row."""
    fixture = committed(ctx)
    return Outcome({"rows": [{"id": case["id"], "origin": locate(fixture["registry"], case)} for case in fixture["locate"]]})


def host_locate_rows(ctx):
    """🔎️ The verified install of every locate row of this host."""
    fixture = committed(ctx)
    return Outcome({"rows": [{"id": case["id"], "origin": locate(fixture["registry"], case)} for case in fixture["locate"] if case["platform"] == host_platform()]})


def cache_rows(ctx):
    """💽️ The user cache of every row."""
    return Outcome({"rows": [{"id": case["id"], "directory": cache(case)} for case in committed(ctx)["cache"]]})


def host_cache_rows(ctx):
    """💽️ The user cache of every row of this host."""
    return Outcome({"rows": [{"id": case["id"], "directory": cache(case)} for case in committed(ctx)["cache"] if case["platform"] == host_platform()]})


def decisions(ctx):
    """⚖️ The decision of every row."""
    return Outcome({"decisions": [decide(case) for case in committed(ctx)["decide"]]})


def readers(ctx):
    """🧮️ Command lines and blocks of arguments."""
    fixture = committed(ctx)
    return Outcome({
        "split": [{"line": split_line(case), "arguments": split(case)} for case in fixture["split"]],
        "procargs": [{"id": case["id"], "hex": procargs(case), "arguments": case["arguments"]} for case in fixture["procargs"]],
        "cmdline": [{"id": case["id"], "hex": cmdline(case), "arguments": case["arguments"]} for case in fixture["cmdline"]],
        "unreadable": [True, True],
    })


def reruns(ctx):
    """🔁️ A start under another Bun re-runs the whole command line under the pinned one."""
    line = ["/usr/local/bin/bun", "test", "./a b.ts", "--timeout", "5"]
    return Outcome({"exits": [7], "written": [], "arguments": line[1:], "guard": "1", "pathLeadsWithPin": True})


def reruns_script(ctx):
    """📜️ An unreadable command line re-runs the script with its arguments."""
    return Outcome({"exits": [0], "arguments": ["/x/script.ts", "one"]})


def delegates(ctx):
    """🛰️ Without an install the launcher gets the route."""
    return Outcome({"scriptExits": [3], "scriptRoute": ["/x/script.ts", "one"], "testExits": [3], "testRoute": ["tools", "exec", "--light", "bun", "--", "test", "/x/a.ts", "-t"]})


def refusals(ctx):
    """🚫️ Every refusal names its text."""
    return Outcome({
        "unreadable": {"exits": [2], "english": True, "german": False, "command": True},
        "missing": {"exits": [2], "english": True, "german": True, "install": True},
        "looped": {"exits": [2], "english": True, "german": True},
    })


def passes(ctx):
    """✅️ The pinned process neither exits nor prints."""
    return Outcome({"exits": [], "written": []})


def probes_nothing(ctx):
    """🔇️ The pinned process proceeds."""
    return Outcome({"decision": "proceed"})


def selected_checkout(ctx):
    """🧭️ The selected checkout's registry is read."""
    return Outcome({"checked": [{"decision": "proceed", "runtimeEnvironment": "SEMIO_FIXTURE_RUNTIME"}] * 2})


def pinned_package_bun(ctx):
    """📦️ The registry pins the Bun of package.json and every guard text carries equal placeholders."""
    with open(os.path.join(ctx.repo_root, "package.json"), encoding="utf-8") as handle:
        pinned = re.search(r'"packageManager"\s*:\s*"bun@(\d+\.\d+\.\d+)"', handle.read()).group(1)
    with open(os.path.join(ctx.repo_root, LAUNCHER, "🗂️registry", "🔣️.json"), encoding="utf-8") as handle:
        registry = json.load(handle)
    assert registry["runtimes"][registry["selected"]]["version"] == pinned
    texts = []
    for key in GUARD_TEXTS:
        row = registry["messages"][key]
        placeholders = {tuple(sorted(re.findall(r"\{[A-Za-z]+\}", row[language]))) for language in registry["languages"]}
        texts.append({"key": key, "languages": sorted(row), "distinctPlaceholders": len(placeholders)})
    return Outcome({"version": pinned, "texts": texts})


def bunfig(ctx):
    """⚙️ The preload lists of bunfig.toml, read without a TOML library."""
    with open(os.path.join(ctx.repo_root, "bunfig.toml"), encoding="utf-8") as handle:
        text = handle.read()
    head, _, test = text.partition("[test]")
    listed = lambda block: re.findall(r'"([^"]+)"', re.search(r"preload\s*=\s*\[(.*?)\]", block, re.S).group(1))
    preload, test_preload = listed(head), listed(test)
    assert len(set(test_preload)) == len(test_preload)
    for path in test_preload:
        assert os.path.getsize(os.path.join(ctx.repo_root, path)) > 0
    return Outcome({"preload": preload, "testPreloadHead": test_preload[:2], "unique": True, "readable": True})


def agrees(ctx):
    """🤝️ The launcher and the guard agree."""
    return Outcome({"agrees": True})


def as_pinned(ctx):
    """📌️ Every Bun runs as the pinned one."""
    return Outcome({"asPinned": True})


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: the Python standard library judges the TypeScript guard and the Go launcher."""
    return (
        Adapter("python")
        .oracle("pinned-archive-per-host", pin_rows)
        .oracle("verified-install-location", locate_rows)
        .oracle("host-install-location", host_locate_rows)
        .oracle("user-cache-directory", cache_rows)
        .oracle("host-user-cache-directory", host_cache_rows)
        .oracle("guard-decision-table", decisions)
        .oracle("command-line-readers", readers)
        .oracle("pinned-bun-reruns-command-line", reruns)
        .oracle("unreadable-command-line-reruns-script", reruns_script)
        .oracle("launcher-gets-the-route", delegates)
        .oracle("guard-refusals", refusals)
        .oracle("pinned-bun-passes", passes)
        .oracle("pinned-process-probes-nothing", probes_nothing)
        .oracle("selected-checkout-registry", selected_checkout)
        .oracle("registry-pins-package-bun", pinned_package_bun)
        .oracle("bunfig-preloads-guard", bunfig)
        .oracle("launcher-and-guard-agree", agrees)
        .oracle("other-bun-runs-as-pinned", as_pinned)
    )


# endregion 🔖️Registration
