"""Independent oracle of the join of the halves of an owner: for the fixture file (argv[1]) it prints, for every merge vector, the facts the join of its target half, input half and command halves answers, or the word refused when a command imports a declaration that the compile of the targets does not read."""
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))


def order(value):
    return value.encode("utf-16-be")


def ordered(values):
    return sorted(values, key=order)


def join(vector):
    base, inputs, commands = vector["base"], vector["input"], vector["commands"]
    read = set(base["files"]) | set(base.get("observedFiles", []))
    for half in commands:
        for importer, _ in half["commandEffects"]["declarations"]:
            if importer not in read:
                return "refused"
    files = set(base["files"])
    for half in commands:
        files |= set(half["files"])
    result = {"project": base["project"], "files": ordered(files)}
    observed = set(base.get("observedFiles", [])) | set((inputs or {}).get("observedFiles", []))
    if "observedFiles" in base or (inputs is not None and "observedFiles" in inputs):
        result["observedFiles"] = ordered(observed - files)
    dependencies = set(base["dependencies"])
    for half in commands:
        dependencies |= set(half["dependencies"])
    result["dependencies"] = ordered(dependencies)
    held = {name: set(values) for name, values in base["dependencyInputs"].items()}
    carets = base.get("crossing", {}).get("carets", [])
    groups = set(base.get("dependencyGroups", ())) | set(carets)
    for half in commands:
        groups.update(half.get("dependencyGroups", ()))
        for name, values in half["dependencyInputs"].items():
            held.setdefault(name, set()).update(values)
        for dependency in half["dependencies"]:
            held.setdefault(dependency, set()).update(carets)
    generated = {name: set(values) for name, values in base.get("generatedDependencies", {}).items()}
    for half in commands:
        for name, values in half.get("generatedDependencies", {}).items():
            generated.setdefault(name, set()).update(values)
    if generated:
        result["generatedDependencies"] = {name: ordered(generated[name]) for name in ordered(generated)}
    result["dependencyInputs"] = {name: ordered(held[name]) for name in ordered(held) if held[name]}
    if groups:
        result["dependencyGroups"] = ordered(groups)
    return result


print(json.dumps([join(vector) for vector in fixture["merges"]], ensure_ascii=False, separators=(",", ":")))
