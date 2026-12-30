"""📊️ Counts the Cargo-owning verify, check and build targets of the tracked projects by what keeps each off the direct route."""
import collections, json, pathlib, re, subprocess, sys

names = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*project.json", ":!.🧬semio"], capture_output=True, check=True, text=True).stdout.split("\0")
shapes, blockers, commands, rows = collections.Counter(), collections.Counter(), collections.Counter(), []
for name in filter(None, names):
    path = pathlib.Path(name)
    if not path.is_file():
        continue
    document = json.loads(path.read_text(encoding="utf-8"))
    owner = path.parent
    manifests = (document.get("metadata") or {})
    native_root = pathlib.Path(manifests.get("nativeRoot", owner))
    cargo = next((root / "Cargo.toml" for root in (owner, native_root) if (root / "Cargo.toml").is_file()), None)
    if cargo is None or "[package]" not in cargo.read_text(encoding="utf-8"):
        continue
    for target, value in (document.get("targets") or {}).items():
        if not re.match(r"(verify|check|build)($|-|:)", target):
            continue
        options = value.get("options") or {}
        command = options.get("command") or options.get("commands") or options.get("nativeOwnerCommand") or ""
        words = command if isinstance(command, str) else json.dumps(command, ensure_ascii=False)
        reasons = [reason for reason, holds in [
            ("wrapped", "nativeOwnerCommand" in options),
            ("rust-build-intent", "rustBuildIntent" in options),
            ("rust-unit-aggregate", "rustUnitAggregate" in options),
            ("compiler-units", "native cargo build --manifest" in words),
            ("cargo-execution", "cargo-execution" in cargo.read_text(encoding="utf-8")),
            ("cached", value.get("cache") is not False),
            ("depends", bool(value.get("dependsOn"))),
        ] if holds]
        shapes[(target.split("-")[0], value.get("executor", "-"))] += 1
        blockers[tuple(reason for reason in reasons if reason not in ("cached", "depends"))] += 1
        commands[re.sub(r"\S*/\S+|\"[^\"]*\"", "…", words)[:90]] += 1
        rows.append({"project": document.get("name"), "root": str(owner), "target": target, "reasons": reasons, "dependsOn": value.get("dependsOn"), "cache": value.get("cache"), "executor": value.get("executor"), "command": words[:200], "inputs": bool(value.get("inputs")), "outputs": bool(value.get("outputs"))})
print("targets", len(rows), "owners", len({row["root"] for row in rows}))
print("by verb and executor", shapes.most_common(10))
print("blockers", blockers.most_common())
print("commands", commands.most_common(12))
plain = [row for row in rows if not set(row["reasons"]) - {"cached", "depends"}]
print("tranche A", len(plain), "uncached", sum(row["cache"] is False for row in plain), "uncached without dependsOn", sum(row["cache"] is False and not row["dependsOn"] for row in plain))
print("dependsOn", collections.Counter(json.dumps(row["dependsOn"], ensure_ascii=False)[:100] for row in plain).most_common(8))
print("cache", collections.Counter(str(row["cache"]) for row in plain))
verb = lambda row: row["target"].split("-")[0]
print("verb, declared cache, declares outputs", sorted(collections.Counter((verb(row), str(row["cache"]), row["outputs"]) for row in plain).items()))
json.dump(plain, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False, indent=1) if len(sys.argv) > 1 else None
