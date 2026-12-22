# 🔎 Read-only sweep: inference definitions in plugin source vs committed descriptors vs live roster
import json, os, re, sys, glob
ROOT = sys.argv[1]
PLUG = os.path.join(ROOT, "✏️s", "🔌️plugins")
LIVE = {"gis", "procedural", "stdio", "wfc", "cad-extension-aec-building", "flow-extension-brep"}
NAME = re.compile(r"infer|derived|lazy|🧠", re.I)
SRC = re.compile(r"inferenceSchema|inference_schema|inference_services|inferenceServices|InferenceService|\binferences\b")
SKIP = {"node_modules", "target", "🧪️tests", "fixtures", "🧫️fixtures", ".cache"}
rows = []
for plugin in sorted(os.listdir(PLUG)):
    base = os.path.join(PLUG, plugin)
    if not os.path.isdir(base):
        continue
    dirs, srcfiles, descs = [], [], []
    for dp, dn, fn in os.walk(base):
        dn[:] = [d for d in dn if d not in SKIP]
        rel = os.path.relpath(dp, base)
        for d in dn:
            if NAME.search(d):
                dirs.append(os.path.join(rel, d))
        for f in fn:
            p = os.path.join(dp, f)
            if f == "🔣️.json" and "🧩️component" in dp:
                descs.append(p)
            elif f.endswith((".rs", ".ts")) and "inference" in p.lower() or (f.endswith((".rs", ".ts")) and f.endswith(".rs")):
                try:
                    if SRC.search(open(p, encoding="utf-8", errors="ignore").read()):
                        srcfiles.append(os.path.relpath(p, base))
                except OSError:
                    pass
    decl = []
    owners = set()
    for d in descs:
        try:
            j = json.load(open(d, encoding="utf-8"))
        except Exception:
            continue
        for a in j.get("contributions", {}).get("artifactContributions", []):
            for i in a.get("inferences", []) or []:
                decl.append(i["inferenceSchema"])
                owners.add(i.get("contributor", i.get("owner")))
        for i in j.get("contributions", {}).get("inferenceServices", []) or []:
            decl.append(i.get("inferenceSchema", "?"))
            owners.add(i.get("owner"))
    live = bool(owners & LIVE)
    rows.append((plugin, len(dirs), len(srcfiles), len(decl), "yes" if decl else "no", "yes" if live else "no", ",".join(sorted(owners)), ";".join(sorted(set(dirs)))[:300], "|".join(sorted(set(decl)))[:200], os.path.relpath(srcfiles[0], base) if srcfiles else ""))
print("plugin\tinfer_dirs\tsrc_files_with_inference\tdescriptor_inferences\tdeclared_in_descriptor\tlive_visible\towners\tdirs\tdescriptor_ids\tfirst_src")
for r in rows:
    print("\t".join(str(x) for x in r))
