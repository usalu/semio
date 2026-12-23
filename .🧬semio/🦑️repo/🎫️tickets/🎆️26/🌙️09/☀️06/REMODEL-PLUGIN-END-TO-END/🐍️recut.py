"""✂️ Prepared next recut of a playground copy, in place and without cloning it: framework, ✏️s and 🌎️hub Rust, Cargo,
WIT and JSON files from the tested copy ~/.rb/rm, the Hub files of 🧾️cut-hub-files.txt and the grant module and the
wasm compute-profile files from the live tree, then the TypeScript hunks of the listed patches. Every replaced file is kept under
🗑️generated/recut-backup. Without --apply nothing but a scratch directory is written.
With --previous-jpeg the copy keeps its JPEG crate and remodel takes the tested sources without 🩹️jpeg-bounded-scaled-decode.patch.
Usage (repo root): python3 -I <ticket>/🐍️recut.py [--apply] [--previous-jpeg] [--containment]"""
import os, shutil, subprocess, sys, tempfile

ticket = os.path.dirname(os.path.abspath(__file__))
live, home = os.getcwd(), os.path.expanduser("~/.rb")
copy, tested = home + "/pg", home + "/rm"
apply = "--apply" in sys.argv[1:]
PATCHES = ["🩹️edit-size-64.patch", "🩹️edit-size-codec.patch", "🩹️edit-size-parse-copy.patch", "🩹️admission-transport.patch",
           "🩹️byte-buffer-base64.patch", "🩹️byte-buffer-base64-export.patch", "🩹️photo-import-40mib.patch", "🩹️mesh-export-speed-2026-12-23.patch", "🩹️turn-refusal-route.patch"]
JPEG_CRATE = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/"
previous_jpeg = "--previous-jpeg" in sys.argv[1:]
SKIPPED = {"node_modules", "target", "🗑️generated", ".cache", "__pycache__"}
backup = ticket + "/🗑️generated/recut-backup"
scratch = tempfile.mkdtemp(prefix="recut-")


def compiled(path):
    name = os.path.basename(path)
    return name.endswith((".rs", ".toml", ".lock", ".wit")) or (name.endswith(".json") and name not in ("package.json", "📋️project.json") and not name.startswith("tsconfig"))


def embedded(path):
    return path.startswith("✏️s/🔌️plugins/📸️remodel/") and "/🖼️assets/" in path and path.endswith(".dsl.semio")


def read(path):
    try:
        with open(path, "rb") as handle:
            return handle.read()
    except (FileNotFoundError, NotADirectoryError):
        return None


def files(root, top):
    for directory, names, entries in os.walk(os.path.join(root, top)):
        names[:] = [name for name in names if name not in SKIPPED]
        for name in entries:
            path = os.path.join(directory, name)
            if name != ".DS_Store" and not os.path.islink(path):
                yield os.path.relpath(path, root)


staged = {}


def current(path):
    return staged[path] if path in staged else read(os.path.join(copy, path))


def published(path):
    return os.path.basename(path) == "🔣️.json" and os.path.exists(os.path.join(copy, os.path.dirname(path), "🛂️.descriptor.semio"))


HELD = ("🔌️plugin/🎞️media/📤️snapshot/🦀️.rs", "✏️editor/🧪️tests/📸️snapshot-export/🦀️.rs", "✏️editor/🧪️tests/🧫️fixtures/📸️snapshot-export/")


with open(ticket + "/🩹️component-build-speed-applied-66b1a3dd.patch", encoding="utf8") as handle:
    PATCHED_COPY = {line[4:].split("\t")[0].strip().split("/", 1)[1] for line in handle if line.startswith("+++ ")}


with open(ticket + "/🩹️dag-design-tokens-2026-12-23.patch", encoding="utf8") as handle:
    PATCHED_COPY |= {line[4:].split("\t")[0].strip().split("/", 1)[1] for line in handle if line.startswith("+++ ")}


with open(ticket + "/🩹️collector-environment-2026-12-23.patch", encoding="utf8") as handle:
    PATCHED_COPY |= {line[4:].split("\t")[0].strip().split("/", 1)[1] for line in handle if line.startswith("+++ ")}


def stage(path, content):
    if path in PATCHED_COPY or published(path) or any(held in path for held in HELD):
        return
    old = current(path)
    if content is not None and (old is None or old.replace(b"\r\n", b"\n") != content.replace(b"\r\n", b"\n")):
        staged[path] = content


for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for path in files(tested, top):
        if compiled(path) or embedded(path) or not os.path.lexists(os.path.join(copy, path)):
            stage(path, read(os.path.join(tested, path)))
for path in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
    stage(path, read(os.path.join(tested, path)))
with open(ticket + "/🧾️cut-hub-files.txt", encoding="utf8") as handle:
    for path in filter(None, (line.strip() for line in handle)):
        stage(path, read(os.path.join(live, path)))
for path in files(live, "🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant"):
    stage(path, read(os.path.join(live, path)))


LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
PROFILE = LIBRARY + "🏗️build/🎚️mode/🦀️profile/"
COMPUTE = [PROFILE + name for name in ("🟦️.ts", "🦀️.rs", "🧬️schema/🔣️.json", "🧪️tests/🟦️.ts", "🧪️tests/🦀️rust/🦀️.rs", "🧪️tests/🧮️compute/🔣️.json")]
COMPUTE += [LIBRARY + name for name in ("🏃️process/🦀️cargo/🎟️admission/🟦️.ts", "⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts",
                                        "🔍️discovery/🕸️runtime/🔎️verification/🎭️actor/🟦️.ts", "🏗️build/⌨️command/🦀️cargo/📥️request/🦀️.rs", "🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🦀️.rs")]
COMPUTE.append("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml")
COMPUTE.append("🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🟦️.ts")
BUNDLE = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/"
COMPUTE += [BUNDLE + name for name in ("🟦️.ts", "🧬️schema/🔣️.json", "🧪️tests/🟦️.ts")]
COMPUTE.append(BUNDLE.replace("🪶️wasm-opt/", "🚀️commands/🟦️.ts"))
COMPUTE += ["🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/" + name for name in ("🟦️.ts", "🧪️tests/🟦️.ts")]
if "--containment" in sys.argv[1:]:
    ENGINE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
    COMPUTE += [ENGINE + name for name in ("🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🔣️.json", "🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🟦️.ts",
                                           "🧱️elements/🏛️ShellHost/🩺️fault/🟦️.ts",
                                           "🧪️tests/🚧️turn-refusal-notice/🟦️.ts", "🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts")]
    COMPUTE += ["🧰️framework/🔨️modules/⏯️tool-run/🟦️.ts", "🧰️framework/🔨️modules/⏯️tool-run/🧬️schema/🔣️.json", "🧰️framework/🔨️modules/⏯️tool-run/🧪️tests/🧫️fixtures/⚖️lifecycle-law.json", "🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧬️schema/🔣️.json"]
for path in COMPUTE:
    content = read(os.path.join(live, path))
    if content is None:
        sys.exit("recut: missing live file " + path)
    stage(path, content)


def sections(text):
    block = []
    for line in text.split("\n"):
        starts = line.startswith("diff ") or line.startswith("--- ")
        if starts and any(row.startswith("+++ ") for row in block):
            yield block
            block = []
        block.append(line)
    if any(row.startswith("+++ ") for row in block):
        yield block


skipped = []
for name in PATCHES:
    text = read(os.path.join(ticket, name)).decode().replace("\r\n", "\n")
    for section in sections(text):
        target = next(row for row in section if row.startswith("+++ "))[4:].split("\t")[0].split("/", 1)[1]
        if compiled(target):
            continue
        local = os.path.join(scratch, target)
        content = current(target)
        os.makedirs(os.path.dirname(local), exist_ok=True)
        if os.path.exists(local):
            os.remove(local)
        if content is not None:
            with open(local, "wb") as handle:
                handle.write(content.replace(b"\r\n", b"\n"))
        body = ("\n".join(section).rstrip("\n") + "\n").encode()
        command = ["/usr/bin/patch", "-p1", "-f", "-s", "-d", scratch, "--no-backup-if-mismatch", "-r", "-"]
        run = lambda extra: subprocess.run(command + extra, input=body, capture_output=True).returncode == 0
        if run(["--dry-run", "-R"]):
            continue
        if not run(["--dry-run", "-N"]):
            skipped.append(f"{name}: {target}")
            continue
        run(["-N"])
        patched = read(local)
        stage(target, patched.replace(b"\n", b"\r\n") if content is not None and b"\r\n" in content else patched)

if previous_jpeg:
    for path in [path for path in staged if path.startswith(JPEG_CRATE)]:
        del staged[path]
    text = read(os.path.join(ticket, "🩹️jpeg-bounded-scaled-decode.patch")).decode().replace("\r\n", "\n")
    for section in sections(text):
        target = next(row for row in section if row.startswith("+++ "))[4:].split("\t")[0].split("/", 1)[1]
        if target.startswith(JPEG_CRATE):
            continue
        content = current(target)
        if content is None:
            continue
        local = os.path.join(scratch, target)
        os.makedirs(os.path.dirname(local), exist_ok=True)
        with open(local, "wb") as handle:
            handle.write(content.replace(b"\r\n", b"\n"))
        body = ("\n".join(section).rstrip("\n") + "\n").encode()
        if subprocess.run(["/usr/bin/patch", "-p1", "-R", "-f", "-s", "-d", scratch, "--no-backup-if-mismatch", "-r", "-"], input=body, capture_output=True).returncode != 0:
            sys.exit("recut: the JPEG patch does not reverse cleanly in " + target)
        with open(local, "rb") as handle:
            reverted = handle.read()
        old = read(os.path.join(copy, target))
        if old is not None and old.replace(b"\r\n", b"\n") == reverted:
            staged.pop(target, None)
        else:
            staged[target] = reverted

for path, content in sorted(staged.items()):
    if not apply:
        break
    target = os.path.join(copy, path)
    if os.path.exists(target):
        os.makedirs(os.path.dirname(os.path.join(backup, path)), exist_ok=True)
        if not os.path.exists(os.path.join(backup, path)):
            shutil.copyfile(target, os.path.join(backup, path))
        os.remove(target)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "wb") as handle:
        handle.write(content)
if apply:
    subprocess.run([sys.executable, "-I", ticket + "/🐍️playground-crates.py", copy], cwd=live, check=True)
shutil.rmtree(scratch)
if "--list" in sys.argv[1:]:
    print("\n".join(sorted(staged)))
print(f"{'wrote' if apply else 'would write'} {len(staged)} files ({sum(map(len, staged.values())) >> 10} KiB), {sum(1 for path in staged if not compiled(path))} of them TypeScript or assets")
for row in skipped:
    print("hunk does not apply (skipped): " + row)
