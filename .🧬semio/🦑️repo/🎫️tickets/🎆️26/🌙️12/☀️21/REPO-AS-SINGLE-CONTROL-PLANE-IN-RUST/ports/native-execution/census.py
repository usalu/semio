"""🧮 Read-only census of authored project manifests: which engine capabilities their targets need, and why the direct route declines them."""
import collections
import json
import os
import re
import subprocess

ROOT = "/Users/ueli/Documents/semio"
MANIFEST = "📋️project.json"
FORBIDDEN = "\"'\\$`|&;<>()[]{}*?!~#"
SHELL = set("\"'$`|&;<>()")
NATIVE_EXECUTORS = ("repo:script", "repo:noop")
CAPS = {
    1: "cached tasks",
    2: "forwarded args",
    3: "object and ^ dependencies",
    4: "several commands / shell forms",
    5: "continuous / readiness",
    6: "Cargo-owned crates",
    7: "orchestration / rustUnit executors",
}


def strip_jsonc(text):
    """🧹 Removes comments and trailing commas outside strings, so JSONC manifests parse as JSON."""
    out, i, n, in_str = [], 0, len(text), False
    while i < n:
        c = text[i]
        if in_str:
            out.append(c)
            if c == "\\":
                out.append(text[i + 1]); i += 2; continue
            if c == '"':
                in_str = False
            i += 1; continue
        if c == '"':
            in_str = True; out.append(c); i += 1; continue
        if text.startswith("//", i):
            j = text.find("\n", i); i = n if j < 0 else j; continue
        if text.startswith("/*", i):
            j = text.find("*/", i + 2); i = n if j < 0 else j + 2; continue
        out.append(c); i += 1
    s = "".join(out)
    out, i, n, in_str = [], 0, len(s), False
    while i < n:
        c = s[i]
        if in_str:
            out.append(c)
            if c == "\\":
                out.append(s[i + 1]); i += 2; continue
            if c == '"':
                in_str = False
            i += 1; continue
        if c == '"':
            in_str = True; out.append(c); i += 1; continue
        if c == ",":
            j = i + 1
            while j < n and s[j] in " \t\r\n":
                j += 1
            if j < n and s[j] in "}]":
                i += 1; continue
        out.append(c); i += 1
    return "".join(out)


def load(path):
    """📥 Parses one JSONC file from disk."""
    with open(path, encoding="utf-8") as handle:
        return json.loads(strip_jsonc(handle.read()))


def tracked(pattern):
    """📚 Lists tracked files matching a git pathspec, NUL-separated and unquoted."""
    result = subprocess.run(
        ["git", "-c", "core.quotepath=false", "-c", "core.fsmonitor=", "ls-files", "-z", "--", pattern],
        cwd=ROOT, capture_output=True, timeout=100, check=True,
    )
    return [item for item in result.stdout.decode("utf-8").split("\0") if item]


def cmd_form(command):
    """🧭 Classifies a command string as a literal repo ./ script call, another literal, or a shell form."""
    if command is None:
        return "none"
    if not any(c in FORBIDDEN or c in "\t\r\n" for c in command) and "  " not in command and not command.endswith(" "):
        words = command.split(" ")
        if words[0] == "repo" and len(words) >= 2 and words[1].startswith("./") and words[1].endswith((".ts", ".mjs", ".js")):
            return "repo-literal"
        return "literal-other"
    return "shell"


def read_fields(target):
    """🧩 Merges the target's options and execution blocks into the execution fields the engine reads."""
    fields = {}
    for key in ("options", "execution"):
        if isinstance(target.get(key), dict):
            fields.update(target[key])
    return fields


def dependency_kinds(target):
    """🔗 Classifies every dependsOn entry by its authored form."""
    kinds, forward = set(), False
    raw = target.get("dependsOn") or []
    raw = [raw] if isinstance(raw, str) else raw
    for entry in raw:
        if isinstance(entry, str):
            if entry.startswith("^"):
                kinds.add("caret")
            elif ":" in entry:
                kinds.add("project")
            elif "*" in entry:
                kinds.add("glob")
            else:
                kinds.add("own")
        elif isinstance(entry, dict):
            kinds.add("object")
            if isinstance(entry.get("projects"), str) and "*" in entry["projects"]:
                kinds.add("glob")
            if entry.get("params") == "forward":
                forward = True
    return kinds, forward


def input_kinds(target):
    """📥 Classifies every inputs entry by its authored form."""
    kinds = set()
    for entry in target.get("inputs") or []:
        if isinstance(entry, dict):
            kinds.update("{" + key + "}" for key in entry)
        elif isinstance(entry, str):
            if entry.startswith("^"):
                kinds.add("^group")
            elif entry.startswith("!") or re.search(r"\{[^{}]*,[^{}]*\}", entry):
                kinds.add("extended glob")
            elif re.fullmatch(r"[A-Za-z0-9_\-]+", entry):
                kinds.add("named group")
            elif re.search(r"[*?\[]", entry):
                kinds.add("glob pattern")
            else:
                kinds.add("literal path")
    return kinds


def sidecar(project_dir):
    """📦 True when a package.json beside the manifest holds the field nx, which the direct route refuses."""
    path = os.path.join(ROOT, project_dir, "package.json")
    if not os.path.isfile(path):
        return False
    try:
        return "nx" in load(path)
    except (ValueError, OSError):
        return False


def extract(target, project_dir, name):
    """🔬 Reduces one authored target to the features the engine's admission checks read."""
    fields = read_fields(target)
    semio = (target.get("metadata") or {}).get("semio") if isinstance(target.get("metadata"), dict) else None
    semio = semio if isinstance(semio, dict) else {}
    executor = target.get("executor")
    exkind = "absent" if executor is None else executor
    cache = target["cache"] if "cache" in target else "absent"
    outputs = target.get("outputs")
    outputs_state = "absent" if outputs is None else ("empty" if not outputs else "declared")
    receipt = any(isinstance(o, str) and ".🧾️store" in o for o in outputs or [])
    commands = fields.get("commands") or target.get("commands")
    command = fields.get("command")
    program = isinstance(fields.get("program"), str) and fields.get("program") != ""
    form = cmd_form(command)
    kinds, forward = dependency_kinds(target)
    cwd = fields.get("cwd", ".")
    tokens_left = False
    if isinstance(cwd, str):
        cwd = cwd if program else cwd.replace("{workspaceRoot}", "").replace("{projectRoot}", project_dir).replace("{projectName}", name)
        tokens_left = "{" in cwd
    else:
        cwd, tokens_left = ".", True
    cwd_ok = not tokens_left and os.path.isdir(os.path.join(ROOT, cwd))
    script_ok = True
    if form == "repo-literal" and not program:
        argv0 = command.split(" ")[1]
        script_ok = os.path.isfile(os.path.normpath(os.path.join(ROOT, cwd, argv0)))
    env = fields.get("env") if isinstance(fields.get("env"), dict) else {}
    cargo_env = any(k in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR") for k in env)
    cfg_beyond = False
    for row in (target.get("configurations") or {}).values():
        extra_keys = set(row.keys()) - {"execution"} if isinstance(row, dict) else {"?"}
        exec_keys = set(row.get("execution", {}).keys()) if isinstance(row, dict) and isinstance(row.get("execution"), dict) else set()
        if extra_keys or exec_keys != {"env"}:
            cfg_beyond = True
    return {
        "exkind": exkind,
        "cache": cache,
        "outputs": outputs_state,
        "receipt": receipt,
        "parallelism_false": target.get("parallelism") is False,
        "continuous": target.get("continuous") is True,
        "ready_when": "readyWhen" in target or "readyWhen" in fields,
        "owner_fields": "nativeOwnerCommand" in fields or "ownerArguments" in fields,
        "commands_list": bool(commands) if isinstance(commands, list) else False,
        "readiness_md": "readiness" in semio,
        "sem_kind": (semio.get("execution") or {}).get("kind") if isinstance(semio.get("execution"), dict) else None,
        "orch": (semio.get("execution") or {}).get("kind") == "orchestration" if isinstance(semio.get("execution"), dict) else False,
        "rust_unit": "rustUnit" in semio,
        "form": form,
        "command_absent": command is None,
        "command_text": command,
        "program": program,
        "forward_all": fields.get("forwardAllArgs", "absent"),
        "args": "args" in fields,
        "dep_kinds": kinds,
        "dep_forward": forward,
        "input_kinds": input_kinds(target),
        "cwd_ok": cwd_ok,
        "script_ok": script_ok,
        "cargo_env": cargo_env,
        "cargo_project": os.path.isfile(os.path.join(ROOT, project_dir, "Cargo.toml")),
        "cargo_word": bool(command) and "cargo" in command.split(" "),
        "cfg_beyond": cfg_beyond,
        "configurations": len(target.get("configurations") or {}),
        "sidecar": False,
    }


def bounds(f, lower):
    """⚖️ Capabilities a target needs under one reading of absent fields; lower reads absent cache as cached and absent executor as unresolved."""
    needs, extra = set(), set()
    cache_on = f["cache"] is True or (lower and f["cache"] == "absent")
    if cache_on or f["receipt"]:
        needs.add(1)
    if f["dep_forward"]:
        needs.add(2)
    if f["dep_kinds"] & {"caret", "object", "glob"}:
        needs.add(3)
    noop = f["exkind"] == "repo:noop"
    if f["commands_list"] or (not noop and not f["program"] and f["form"] != "repo-literal"):
        needs.add(4)
    if f["continuous"] or f["ready_when"] or f["owner_fields"] or f["readiness_md"]:
        needs.add(5)
    if f["cargo_project"] or f["cargo_env"] or f["cargo_word"]:
        needs.add(6)
    if f["orch"] or f["rust_unit"]:
        needs.add(7)
    ex = f["exkind"]
    if ex == "absent":
        if lower:
            extra.add("executor unresolved")
    elif ex not in NATIVE_EXECUTORS:
        needs.add(6 if re.search(r"rust|cargo", ex, re.I) else 7)
    if f["cfg_beyond"]:
        extra.add("configurations beyond env")
    if f["sidecar"]:
        extra.add("project sidecar")
    return needs, extra


def first_decline(f, lower):
    """🧱 The first refusal the engine's step() would raise, in its check order; None when native."""
    ex = f["exkind"] if f["exkind"] != "absent" else ("repo:script" if not lower else "unresolved")
    cache_on = f["cache"] is True or (lower and f["cache"] == "absent")
    if f["sidecar"]:
        return "sidecar"
    if f["continuous"]:
        return "continuous"
    if f["orch"]:
        return "orchestration"
    if f["rust_unit"]:
        return "rustUnit"
    if f["commands_list"]:
        return "commands"
    if f["owner_fields"]:
        return "native-owner-command / owner-arguments"
    if f["ready_when"]:
        return "ready-when"
    if cache_on:
        return "cached"
    if f["receipt"]:
        return "receipt"
    if f["cargo_env"]:
        return "cargo"
    if ex == "unresolved":
        return "executor unresolved"
    if ex not in NATIVE_EXECUTORS:
        return "executor:" + ex
    if ex == "repo:noop":
        return None
    if not f["program"] and f["form"] != "repo-literal":
        return "executor:command (shell)"
    if not f["cwd_ok"]:
        return "directory"
    if not f["program"] and not f["script_ok"]:
        return "script"
    return None


def main():
    files = [p for p in tracked("*project.json") if not p.startswith(".🧬semio")]
    names = collections.Counter(os.path.basename(p) for p in files)
    manifests = [p for p in files if os.path.basename(p) == MANIFEST]
    print("project.json files outside .🧬semio by basename:", dict(names))
    print("manifests (📋️project.json):", len(manifests))

    records, unparsed, no_targets = [], 0, 0
    for rel in manifests:
        project_dir = os.path.dirname(rel)
        try:
            data = load(os.path.join(ROOT, rel))
        except (ValueError, OSError):
            unparsed += 1
            continue
        name = data.get("name") or project_dir
        targets = data.get("targets")
        if not isinstance(targets, dict) or not targets:
            no_targets += 1
            continue
        side = sidecar(project_dir)
        for tname, target in targets.items():
            if not isinstance(target, dict):
                continue
            f = extract(target, project_dir, name)
            f["sidecar"] = side
            label = f"{name}:{tname}"
            lo, lo_x = bounds(f, True)
            hi, hi_x = bounds(f, False)
            plain = dict(f, sidecar=False)
            records.append({"label": label, "f": f, "lo": lo, "lo_x": lo_x, "hi": hi, "hi_x": hi_x,
                            "decl_lo": first_decline(f, True), "decl_hi": first_decline(f, False),
                            "lo_ns": bounds(plain, True)[0], "hi_ns": bounds(plain, False)[0],
                            "lo_ns_x": bounds(plain, True)[1], "hi_ns_x": bounds(plain, False)[1]})

    total = len(records)
    print(f"unparsed manifests: {unparsed}; manifests without targets: {no_targets}; targets: {total}; projects: {len({r['label'].split(':')[0] for r in records})}")

    def tally(key, fn):
        c = collections.Counter()
        for r in records:
            for v in fn(r["f"]) if callable(fn) else [fn]:
                c[v] += 1
        return c

    print("\n== AUTHORED FEATURE COUNTS (targets) ==")
    for title, c in [
        ("executor", tally("", lambda f: [f["exkind"]])),
        ("cache", tally("", lambda f: [str(f["cache"])])),
        ("outputs", tally("", lambda f: [f["outputs"]])),
        ("receipt outputs", tally("", lambda f: ["yes" if f["receipt"] else "no"])),
        ("parallelism false", tally("", lambda f: ["yes" if f["parallelism_false"] else "no"])),
        ("continuous true", tally("", lambda f: ["yes" if f["continuous"] else "no"])),
        ("readyWhen", tally("", lambda f: ["yes" if f["ready_when"] else "no"])),
        ("metadata.semio.readiness", tally("", lambda f: ["yes" if f["readiness_md"] else "no"])),
        ("metadata.semio.execution.kind", tally("", lambda f: [str(f["sem_kind"])])),
        ("rustUnit", tally("", lambda f: ["yes" if f["rust_unit"] else "no"])),
        ("configurations (count>0)", tally("", lambda f: ["yes" if f["configurations"] else "no"])),
        ("configurations beyond env", tally("", lambda f: ["yes" if f["cfg_beyond"] else "no"])),
        ("command form", tally("", lambda f: [f["form"]])),
        ("commands list", tally("", lambda f: ["yes" if f["commands_list"] else "no"])),
        ("program", tally("", lambda f: ["yes" if f["program"] else "no"])),
        ("forwardAllArgs", tally("", lambda f: [str(f["forward_all"])])),
        ("args", tally("", lambda f: ["yes" if f["args"] else "no"])),
        ("dependsOn forms", tally("", lambda f: sorted(f["dep_kinds"]) or ["none"])),
        ("dependsOn params forward", tally("", lambda f: ["yes" if f["dep_forward"] else "no"])),
        ("inputs forms", tally("", lambda f: sorted(f["input_kinds"]) or ["none"])),
    ]:
        print(f"-- {title}: " + ", ".join(f"{k}={v}" for k, v in c.most_common()))

    print("\n== FIRST DECLINE REASON (step order; lower | upper) ==")
    lo_c = collections.Counter(r["decl_lo"] or "native" for r in records)
    hi_c = collections.Counter(r["decl_hi"] or "native" for r in records)
    for k in sorted(set(lo_c) | set(hi_c), key=lambda k: -max(lo_c[k], hi_c[k])):
        print(f"{k}: {lo_c[k]} | {hi_c[k]}")

    print("\n== CAPABILITY NEEDS (non-exclusive, targets) lower | upper ==")
    for cap, label in CAPS.items():
        print(f"({cap}) {label}: {sum(cap in r['lo'] for r in records)} | {sum(cap in r['hi'] for r in records)}")
    print("unlisted residual: " + ", ".join(f"{k}={v}" for k, v in collections.Counter(x for r in records for x in r["lo_x"]).items()) + " | " +
          ", ".join(f"{k}={v}" for k, v in collections.Counter(x for r in records for x in r["hi_x"]).items()))

    for variant, (lo_key, hi_key, lox, hix) in {
        "with project sidecar refusal": ("lo", "hi", "lo_x", "hi_x"),
        "sidecar refusal ignored": ("lo_ns", "hi_ns", "lo_ns_x", "hi_ns_x"),
    }.items():
        print(f"\n== CUMULATIVE NATIVE TARGETS, {variant} (lower | upper) of {total} ==")
        base_lo = sum(1 for r in records if not r[lo_key] and not r[lox])
        base_hi = sum(1 for r in records if not r[hi_key] and not r[hix])
        print(f"(0) baseline, no capability needed: {base_lo} | {base_hi}")
        for i in range(1, 8):
            allowed = set(range(1, i + 1))
            lo_n = sum(1 for r in records if r[lo_key] <= allowed and not r[lox])
            hi_n = sum(1 for r in records if r[hi_key] <= allowed and not r[hix])
            print(f"+({i}) {CAPS[i]}: {lo_n} | {hi_n}")
        print(f"residual after (1)-(7): {sum(1 for r in records if r[lox] or not r[lo_key] <= set(range(1, 8)))} | {sum(1 for r in records if r[hix] or not r[hi_key] <= set(range(1, 8)))}")
    print(f"projects with a package.json holding the field nx (sidecar): {len({r['label'].split(':')[0] for r in records if r['f']['sidecar']})}")

    print("\n== EXAMPLES: targets that need each capability (non-exclusive, upper bound, sidecar ignored) ==")
    for cap, label in CAPS.items():
        names = [r["label"] for r in sorted(records, key=lambda r: r["label"]) if cap in r["hi_ns"]]
        print(f"({cap}) {label}: {len(names)}")
        for name in names[:5]:
            print("    " + name)

if __name__ == "__main__":
    main()
