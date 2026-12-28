"""📸️ Mirrors the given sources (the live tree or the sealed cut the components were built from) into a work folder (copy-on-write where the file system has it), links the installed packages and puts the chosen finished products in place."""
import ctypes, os, shutil, subprocess, sys

live, work, products, origin = (os.path.realpath(argument) for argument in sys.argv[1:5])
skipped = {".git", ".cache", "target", "node_modules", "🎫️tickets", "🗑️generated", "trial-dist", "release-dist"}
own = {"release.vite.config.ts"}
clonefile = getattr(ctypes.CDLL(None, use_errno=True), "clonefile", None) if sys.platform == "darwin" else None


def copy(source, target):
    if os.path.lexists(target):
        os.remove(target)
    if clonefile is None or clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
        shutil.copy2(source, target)


def relink(source, target):
    link = os.readlink(source)
    held = next((root for root in (live, origin) if link.startswith(root + os.sep)), None)
    if held is not None and os.sep + ".cache" + os.sep not in link:
        link = work + link[len(held):]
    elif not os.path.isabs(link):
        link = os.path.normpath(os.path.join(os.path.dirname(source), link))
    if os.path.islink(target) and os.readlink(target) == link:
        return
    if os.path.lexists(target):
        os.remove(target) if not os.path.isdir(target) or os.path.islink(target) else shutil.rmtree(target)
    os.symlink(link, target)


def mirror_packages(source, target):
    os.makedirs(target, exist_ok=True)
    for name in os.listdir(source):
        entry, out = os.path.join(source, name), os.path.join(target, name)
        if os.path.islink(entry):
            relink(entry, out)
        elif name.startswith("@") and os.path.isdir(entry):
            mirror_packages(entry, out)
        elif not os.path.lexists(out):
            os.symlink(entry, out)


changed = 0


def mirror(source, target):
    global changed
    os.makedirs(target, exist_ok=True)
    present = set()
    with os.scandir(source) as entries:
        for entry in entries:
            out = os.path.join(target, entry.name)
            if entry.name == "node_modules":
                present.add(entry.name)
                real = os.path.realpath(entry.path)
                if source in (live, os.path.join(live, "✏️s")):
                    if os.path.islink(out):
                        os.remove(out)
                    mirror_packages(real, out)
                elif not os.path.lexists(out):
                    os.symlink(real, out)
                continue
            if entry.name in skipped:
                continue
            present.add(entry.name)
            try:
                if entry.is_symlink():
                    relink(entry.path, out)
                elif entry.is_dir():
                    mirror(entry.path, out)
                elif entry.is_file():
                    fact = entry.stat()
                    try:
                        old = os.lstat(out)
                    except FileNotFoundError:
                        old = None
                    if old is None or old.st_size != fact.st_size or old.st_mtime_ns != fact.st_mtime_ns:
                        copy(entry.path, out)
                        changed += 1
            except FileNotFoundError:
                continue
    for name in os.listdir(target):
        if name in present or name in skipped or (target == work and name in own):
            continue
        stale = os.path.join(target, name)
        shutil.rmtree(stale) if os.path.isdir(stale) and not os.path.islink(stale) else os.remove(stale)


mirror(live, work)
skip = os.path.join(work, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts")
text = open(skip, encoding="utf-8", newline="").read()
old = "    const stat = await lstat(manifestPath);"
if old in text:
    os.remove(skip)
    open(skip, "w", encoding="utf-8", newline="").write(text.replace(old, '    const stat = await lstat(manifestPath).catch(() => undefined);\n    if (!stat) { console.warn(`[release] product not in these products, skipped: ${source.root}`); continue; }'))
into = os.path.join(work, ".cache/b/p/m")
os.makedirs(into, exist_ok=True)
for name in ("browser", "infinite"):
    shutil.rmtree(os.path.join(into, name), ignore_errors=True)
    source = os.path.join(products, name)
    if os.path.isdir(source):
        subprocess.run(["cp", "-Rc" if sys.platform == "darwin" else "-R", source, os.path.join(into, name)], check=True)
print(f"[snapshot] {changed} source files copied, products of {os.path.basename(products)[:12]}")
