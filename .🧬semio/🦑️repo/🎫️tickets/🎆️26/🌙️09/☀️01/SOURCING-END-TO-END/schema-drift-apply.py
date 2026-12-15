import sys, importlib.util, difflib
T = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
spec = importlib.util.spec_from_file_location("m", T + "/schema-drift-merge.py"); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
dry = "--apply" not in sys.argv
JOBS = [
 ("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json", "1796956512951", [("member", "/definitions", "FloorCase"), ("member", "/definitions", "ReuseCase")]),
 ("🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json", "1796965389294", [("member", "/$defs", "TrustedBundleGroupedPackageV1"), ("member", "/$defs", "TrustedBundleMixedV1")]),
]
for rel, h, ops in JOBS:
    old = open(m.R + "/" + rel, encoding="utf-8").read()
    new = m.run(rel, h, ops, dry=dry)
    if dry:
        d = list(difflib.unified_diff(old.splitlines(), new.splitlines(), lineterm="", n=1))
        print(rel[-50:], "diff lines", len(d)); print("\n".join(d[:30])); print("..."); print("\n".join(d[-12:]))
