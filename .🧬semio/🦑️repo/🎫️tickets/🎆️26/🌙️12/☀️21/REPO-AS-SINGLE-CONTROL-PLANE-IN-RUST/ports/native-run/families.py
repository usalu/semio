import collections, json, os, re, subprocess
names = subprocess.run(["git", "ls-files", "-z", "--", "*project.json", ":!.🧬semio"], capture_output=True, check=True, text=True).stdout.split("\0")
families, meta = collections.Counter(), collections.Counter()
for name in filter(None, names):
    if not os.path.isfile(name): continue
    document = json.load(open(name, encoding="utf-8"))
    root = os.path.dirname(name)
    for target, value in (document.get("targets") or {}).items():
        if not re.match(r"check($|-|:)", target): continue
        script = os.path.join(root, "📜️script.ts")
        text = open(script, encoding="utf-8").read() if os.path.isfile(script) else ""
        called = sorted(set(re.findall(r"\b(run[A-Za-z]*(?:PackageMain|ScriptProgram|Main))\b", text)))
        family = ",".join(called) or ("own router" if "ScriptRouter" in text else "no script" if not text else "other")
        families[family] += 1
        meta[(family, "artifactPackage" in (document.get("metadata", {}).get("semio") or {}), os.path.isfile(os.path.join(root, "tsconfig.json")), os.path.isfile(os.path.join(root, "Cargo.toml")))] += 1
print(sum(families.values()), families.most_common(8))
for key, count in meta.most_common(12): print(count, key)
