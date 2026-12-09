"""Independent reading of the runner rules of `repo test-file`: which rules a file matches and what it is declared as (runner, environment, needs), what DOM the source of an unowned Vitest file needs, which runner a source imports, what the whole tree resolves to, which cargo selection a Rust test file maps to and how cargo's counts add up, written from the documented rules and the standard library only."""
import json
import posixpath
import re
import sys
import tomllib


def extension(path):
    base = posixpath.basename(path)
    cut = base.rfind(".")
    return "" if cut < 0 else base[cut:]


def covers(path, file):
    return file == path or file.startswith(path + "/")


def matching(rules, file, facts):
    ext = extension(file)
    found = []
    for rule in rules["rules"]:
        if ext not in rule["extensions"]:
            continue
        if "imports" in rule and facts["imported"] not in rule["imports"]:
            continue
        if "owners" in rule and facts["owner"] not in rule["owners"]:
            continue
        if "sources" in rule and facts["source"] not in rule["sources"]:
            continue
        if "under" in rule and not any(covers(p, file) for p in rule["under"]):
            continue
        if "outside" in rule and any(covers(p, file) for p in rule["outside"]):
            continue
        found.append(rule)
    return found


def declared(rules, file, facts):
    found = matching(rules, file, facts)
    if len(found) != 1:
        return None
    rule = found[0]
    runner = next(r for r in rules["runners"] if r["id"] == rule["runner"])
    environment = facts.get("config") if rule["environment"] == "config" else rule["environment"]
    for row in rules["exceptions"]:
        if row["file"] == file:
            environment = row["environment"]
    if environment is None:
        return None
    needs = {}
    for key in ("managed", "system", "conditions"):
        ids = []
        for source in (runner.get("needs", {}), rule.get("needs", {})):
            for item in source.get(key, []):
                if item not in ids:
                    ids.append(item)
        if ids:
            needs[key] = ids
    return {"runner": runner["id"], "environment": environment, "declaration": rule["id"], "needs": needs}


TOKEN = re.compile(r"""//[^\n]*|/\*.*?(?:\*/|\Z)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?|`(?:\\.|[^`\\])*`?|(?<![\w$.])import(?![\w$])(?!\s*[(.])(?P<clause>[^"'`;]*?)(?P<q>["'])(?:\\.|(?!(?P=q))[^\n])*(?P=q)""", re.S)


def scan(text):
    comments, imports = [], []
    for token in TOKEN.finditer(text):
        found = token.group(0)
        if found.startswith("//") or found.startswith("/*"):
            comments.append(found)
        elif found.startswith("import"):
            imports.append(found)
    return comments, imports


def imported(rules, text):
    statements = ";\n".join(scan(text)[1])
    found = [r["id"] for r in rules["runners"] if r["imports"] and any(m in statements for m in r.get("markers", [""])) and re.search("|".join(r["imports"]), statements)]
    return "none" if not found else found[0] if len(found) == 1 else "both"


def code(text):
    out = []
    at = 0
    n = len(text)
    while at < n:
        c = text[at]
        if text.startswith("//", at):
            end = text.find("\n", at)
            at = n if end < 0 else end
        elif text.startswith("/*", at):
            end = text.find("*/", at + 2)
            at = n if end < 0 else end + 2
        elif c in "\"'":
            end = at + 1
            while end < n and text[end] != c and text[end] != "\n":
                end += 2 if text[end] == "\\" else 1
            out.append(c + c)
            at = end + 1
        elif c == "`":
            end = at + 1
            body = []
            while end < n and text[end] != "`":
                if text[end] == "\\":
                    end += 2
                    continue
                if text.startswith("${", end):
                    depth = 1
                    close = end + 2
                    while close < n and depth:
                        depth += text[close] == "{"
                        depth -= text[close] == "}"
                        close += 1
                    body.append(" " + text[end + 2:close - 1] + " ")
                    end = close
                    continue
                end += 1
            out.append("``" + "".join(body))
            at = end + 1
        else:
            out.append(c)
            at += 1
    return "".join(out)


def source_kind(sources, text):
    comments, imports = scan(text)
    read = "\n".join(comments + imports + [code(text)])
    if re.search("|".join(sources["browser"]), read):
        return "browser"
    if re.search("|".join(sources["dom"]), read):
        return "dom"
    if re.search(sources["globals"], re.sub(sources["guard"], "", code(text))):
        return "dom"
    return "api" if re.search(sources["api"], code(text)) else "plain"


def facts_of(rules, text, owner, config):
    found = imported(rules, text)
    facts = {"imported": found, "owner": owner, "source": source_kind(rules["sources"], text) if found == "vitest" and owner == "nobody" else "plain"}
    if config is not None:
        facts["config"] = config
    return facts


def cargo(rules, files, module_owners, uncertain_module_owners, file):
    has_package = False
    included = []
    directory = posixpath.dirname(file) or "."
    while True:
        for location in rules["native"]["cargo"]["manifestLocations"]:
            candidate = directory if location == "." else posixpath.join(directory, location)
            manifest = posixpath.normpath(posixpath.join(candidate, rules["native"]["cargo"]["manifest"]))
            if manifest not in files:
                continue
            data = tomllib.loads(files[manifest])
            crate = data.get("package", {}).get("name")
            if crate is None:
                continue
            has_package = True
            lib = data.get("lib", {})
            lib_path = posixpath.normpath(posixpath.join(candidate, lib.get("path", "src/lib.rs")))
            if ("lib" in data or data["package"].get("autolib", True)) and lib.get("test", True) and lib_path in files:
                if file in uncertain_module_owners.get(lib_path, []):
                    return {"refusal": "runner.cargo-conditional"}
                if file == lib_path or file in module_owners.get(lib_path, []):
                    included.append({"crate": crate, "kind": "lib", "target": None, "manifest": manifest, "arguments": rules["native"]["cargo"]["arguments"] + ["test", "--manifest-path", manifest, "-p", crate, "--lib"]})
            tests = list(data.get("test", []))
            conventional = re.fullmatch(r"tests/(?:([^/]+)\.rs|([^/]+)/main\.rs)", posixpath.relpath(file, candidate))
            auto = data["package"].get("autotests", not tests or data["package"].get("edition") in ("2018", "2021", "2024"))
            if conventional and auto:
                name = conventional[1] or conventional[2]
                if not name.startswith(".") and not any(row["name"] == name or "path" in row and posixpath.normpath(posixpath.join(candidate, row["path"])) == file for row in tests):
                    tests.append({"name": name})
            for test in tests:
                if "path" in test:
                    root = posixpath.normpath(posixpath.join(candidate, test["path"]))
                else:
                    names = (f'tests/{test["name"]}.rs', f'tests/{test["name"]}/main.rs')
                    roots = [posixpath.normpath(posixpath.join(candidate, name)) for name in names]
                    roots = [root for root in roots if root in files]
                    if len(roots) != 1:
                        continue
                    root = roots[0]
                selection = {"crate": crate, "kind": "test", "target": test["name"], "manifest": manifest, "arguments": rules["native"]["cargo"]["arguments"] + ["test", "--manifest-path", manifest, "-p", crate, "--test", test["name"]]}
                if file in uncertain_module_owners.get(root, []):
                    return {"refusal": "runner.cargo-conditional"}
                if root == file or file in module_owners.get(root, []):
                    included.append(selection)
        if directory in (".", "/"):
            break
        directory = posixpath.dirname(directory) or "."
    if len(included) > 1:
        return {"refusal": "runner.cargo-ambiguous"}
    if included:
        return included[0]
    return {"refusal": "runner.cargo-target" if has_package else "runner.cargo-manifest"}


def golang(rules, files, file):
    package = posixpath.dirname(file) or "."
    directory = package
    while True:
        if posixpath.normpath(posixpath.join(directory, rules["native"]["go"]["manifest"])) in files:
            inside = posixpath.relpath(package, directory)
            return {"directory": directory, "manifest": posixpath.normpath(posixpath.join(directory, rules["native"]["go"]["manifest"])), "arguments": ["test", "." if inside == "." else "./" + inside]}
        if directory in (".", "/"):
            return {"refusal": "runner.go-module"}
        directory = posixpath.dirname(directory) or "."


def counts(output):
    pass_, fail, found = 0, 0, False
    for m in re.finditer(r"^test result: \w+\. (\d+) passed; (\d+) failed;", output, re.M):
        found = True
        pass_ += int(m.group(1))
        fail += int(m.group(2))
    return {"pass": pass_, "fail": fail} if found else None


def tree(rules, root, files, table_owned, configs):
    out = {}
    for file in files:
        if extension(file) in (".ts", ".tsx", ".mts", ".js", ".mjs"):
            with open(posixpath.join(root, file), encoding="utf8", errors="replace") as handle:
                text = handle.read()
            owner = "table" if file in table_owned else "config" if file in configs else "nobody"
            facts = facts_of(rules, text, owner, configs.get(file))
        else:
            facts = {"imported": "none", "owner": "nobody", "source": "plain"}
        out[file] = {"rules": [r["id"] for r in matching(rules, file, facts)], "declared": declared(rules, file, facts), "facts": facts}
    return out


def main():
    command = sys.argv[1]
    data = json.load(sys.stdin)
    rules = data["rules"]
    if command == "resolution":
        out = [{"rules": [r["id"] for r in matching(rules, case["file"], case["facts"])], "declared": declared(rules, case["file"], case["facts"])} for case in data["cases"]]
    elif command == "imports":
        out = [imported(rules, case["text"]) for case in data["cases"]]
    elif command == "source":
        out = [source_kind(rules["sources"], case["text"]) for case in data["cases"]]
    elif command == "tree":
        out = tree(rules, data["root"], data["files"], set(data["tableOwned"]), data["configs"])
    elif command == "cargo":
        out = [cargo(rules, data["files"], data["moduleOwners"], data.get("uncertainModuleOwners", {}), case["file"]) for case in data["cases"]]
    elif command == "cargo-sibling":
        out = []
        for case in data["cases"]:
            matches, unresolved = [], False
            for manifest in case["manifests"]:
                document = tomllib.loads(data["files"][manifest])
                lib = document.get("lib", {}).get("path")
                if lib is not None and document.get("lib", {}).get("test", True):
                    source = posixpath.normpath(posixpath.join(posixpath.dirname(manifest), lib))
                    text = data["files"].get(source, "")
                    modules = [posixpath.normpath(posixpath.join(posixpath.dirname(source), path)) for path in re.findall(r'#\[cfg\(test\)\]\s*#\[path\s*=\s*r?"([^"]+)"\]\s*mod\s+\w+\s*;', text)]
                    if case["file"] in modules:
                        matches.append((document["package"]["name"], None))
                    features = re.findall(r'#\[cfg\(feature\s*=\s*"[^"]+"\)\]\s*#\[path\s*=\s*r?"([^"]+)"\]\s*mod\s+\w+\s*;', text)
                    unresolved |= any(posixpath.normpath(posixpath.join(posixpath.dirname(source), path)) == case["file"] for path in features)
                for target in document.get("test", []):
                    source = posixpath.normpath(posixpath.join(posixpath.dirname(manifest), target["path"]))
                    text = data["files"].get(source, "")
                    modules = [posixpath.normpath(posixpath.join(posixpath.dirname(source), path)) for path in re.findall(r'#\[path\s*=\s*"([^"]+)"\]\s*mod\s+\w+\s*;', text)]
                    if case["file"] == source or case["file"] in modules:
                        matches.append((document["package"]["name"], target["name"]))
            out.append({"refusal": "runner.cargo-conditional"} if unresolved else {"refusal": "runner.cargo-ambiguous"} if len(matches) > 1 else {"crate": matches[0][0], "target": matches[0][1]} if matches else {"refusal": "runner.cargo-target"})
    elif command == "go":
        out = [golang(rules, data["files"], case["file"]) for case in data["cases"]]
    elif command == "suite-tools":
        imports = re.compile(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+\.ts)["']""")
        out = []
        for case in data["cases"]:
            seen, pending, used = set(), [case["file"]], False
            while pending and len(seen) < rules["closure"]["maximumFiles"]:
                path = pending.pop()
                if path in seen:
                    continue
                seen.add(path)
                source = data["files"].get(path, "")
                used |= any(hint in source for hint in rules["hints"]["python"])
                for spec in imports.findall(source):
                    target = posixpath.normpath(posixpath.join(posixpath.dirname(path), spec))
                    if rules["closure"]["directory"] in target.split("/")[:-1]:
                        pending.append(target)
            out.append(used)
    elif command == "case-features":
        from pathlib import PurePosixPath
        out = []
        for case in data["cases"]:
            file = PurePosixPath(case["file"])
            owned = file.name in data["adapters"] and file.parent.parent.name == data["collection"]
            out.append(str(file.with_name(data["feature"])) if owned else None)
    elif command == "counts":
        out = [counts(case["output"]) for case in data["cases"]]
    else:
        raise SystemExit("unknown command")
    json.dump(out, sys.stdout, ensure_ascii=False)


if __name__ == "__main__":
    main()
