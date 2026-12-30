import os,re,sys
base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
build=base+"🏗️build/"
entries={
 "door (light route)":build+"🚪️door/🟦️.ts",
 "runtime kernel":build+"⌨️command/⚙️runtime/🟦️.ts",
 "cache kernel":build+"⌨️command/💾️cache/🟦️.ts",
 "tools verify":build+"🧰️tool-setup/⌨️command/🟦️.ts",
 "preflight":build+"🩺️preflight/🟦️.ts",
 "remote-cache evidence/status/gc":build+"🌐️remote-cache/⌨️command/🟦️.ts",
 "cache gc/verify":build+"🧹️cache-gc/⌨️command/🟦️.ts",
 "fleet broken":build+"💥️broken/⌨️command/🟦️.ts",
 "fleet hosts/mesh/hostname":build+"🚢️fleet-status/⌨️command/🟦️.ts",
 "fleet schedule":build+"🏥️compile-health/⌨️command/🟦️.ts",
 "fleet collect":build+"🧺️fleet-collect/⌨️command/🟦️.ts",
 "scheduler cancel/prioritize":build+"🗓️scheduler/⌨️command/🟦️.ts",
 "land verify/baseline/rollback":build+"🚉️land/⌨️command/🟦️.ts",
 "stage":build+"🚉️land/🎭️stage-run/⌨️command/🟦️.ts",
 "remote-execution serve/workers":build+"🌐️remote-execution/⌨️command/🟦️.ts",
 "verify":base+"🎛️commands/✅️verify/🌳️root/🟦️.ts",
}
specifier=re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)["'](\.{1,2}/[^"']+)["']''')
dynamic=re.compile(r'''\bimport\s*\(\s*["'](\.{1,2}/[^"']+)["']''')
def closure(entry,static):
    seen,stack,lines=set(),[os.path.normpath(entry)],0
    while stack:
        path=stack.pop()
        if path in seen or not os.path.isfile(path): continue
        seen.add(path)
        text=open(path,encoding="utf-8").read()
        if path.endswith(".json"): continue
        lines+=text.count("\n")
        text=re.sub(r'(?m)^\s*import\s+type\s.*$','',text)
        skipped=set(dynamic.findall(text)) if static else set()
        for name in specifier.findall(text):
            if name not in skipped: stack.append(os.path.normpath(os.path.join(os.path.dirname(path),name)))
    return len(seen),lines
for label,entry in entries.items():
    if not os.path.isfile(entry): print(label,"missing"); continue
    own=open(entry,encoding="utf-8").read().count("\n")
    s,a=closure(entry,True),closure(entry,False)
    print(f"{label:34} own {own:5} static {s[0]:4} files {s[1]:7} lines | with lazy {a[0]:4} files {a[1]:7} lines")
