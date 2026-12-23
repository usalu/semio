"""🧷 Keeps the framework facade in step with its crates: takes out names that no source defines and puts them back once a source does. Usage: python3 facade-names.py out|watch"""
import json, os, re, subprocess, sys, time

FACADE = next(os.path.join("🧰️framework/📦️packages/🦀️rust", name) for name in os.listdir("🧰️framework/📦️packages/🦀️rust") if name.endswith(".rs"))
HELD = os.path.join(os.path.dirname(os.path.abspath(__file__)), "facade-names.json")
CRATES = {
    "semio_framework_kernel_history": ("🧰️framework/🔨️modules/🎠️kernel/📜️history", ["history_head_edit_id"]),
    "semio_framework_manifest_app_surface": ("🧰️framework/🔨️modules/🛂️manifest", ["args_require_staged_form"]),
    "semio_framework_manifest_contribution": ("🧰️framework/🔨️modules/🛂️manifest", ["INFERENCE_ARTIFACT_PACK_MEMBER", "INFERENCE_DOCUMENT_DEPENDENCY", "INFERENCE_MEMBER_TOO_LARGE"]),
    "semio_framework_manifest_plugin": ("🧰️framework/🔨️modules/🛂️manifest", ["ChildSlotDeclaration", "GUEST_COMMIT_WITNESS_VERSION"]),
}

def defined(folder, name):
    found = subprocess.run(["grep", "-rlE", rf"\b(fn|const|struct|enum|type|static) {name}\b", folder, "--include=*.rs"], capture_output=True, text=True).stdout
    return any("/.cache/" not in line and "🧪" not in line for line in found.splitlines())

def rewrite(change):
    text = open(FACADE, encoding="utf-8").read()
    new = change(text)
    if new != text:
        open(FACADE, "w", encoding="utf-8").write(new)
    return new != text

def uses(crate):
    return re.compile(r"(pub use " + crate + r"::\{)([^{}]*)(\};)")

def out():
    taken = {}
    def change(text):
        for crate, (folder, names) in CRATES.items():
            lacking = [name for name in names if not defined(folder, name)]
            def edit(match):
                parts = [part.strip() for part in match.group(2).split(",") if part.strip()]
                gone = [part for part in parts if part in lacking]
                if gone:
                    taken.setdefault(crate, []).append(gone)
                return match.group(1) + ", ".join(part for part in parts if part not in lacking) + match.group(3)
            text = uses(crate).sub(edit, text)
        return text
    rewrite(change)
    if taken:
        json.dump(taken, open(HELD, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("taken out", taken)

def back():
    held = json.load(open(HELD, encoding="utf-8"))
    for crate, groups in list(held.items()):
        names = sorted({name for group in groups for name in group})
        if not all(defined(CRATES[crate][0], name) for name in names):
            continue
        rewrite(lambda text: uses(crate).sub(lambda match: match.group(1) + match.group(2).rstrip().rstrip(",") + "".join(f", {name}" for name in names if not re.search(rf"\b{name}\b", match.group(2))) + match.group(3), text))
        del held[crate]
        json.dump(held, open(HELD, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
        print(time.strftime("%H:%M:%S"), "put back", crate, names, flush=True)
    return held

if sys.argv[1] == "out":
    out()
else:
    while back():
        time.sleep(60)
