"""🗂️ Independent oracle of the manifest list: builds the tree of the fixture, applies each step and prints the sorted manifests a plain walk finds after it, last the walk of the overlay."""
import json, os, shutil, sys, tempfile

EXCLUDED = {"target", "node_modules", ".cache", ".git", "tmp", "temp", "dist", "__pycache__"}


def write(root, files):
    for path, text in files.items():
        os.makedirs(os.path.dirname(os.path.join(root, path)) or root, exist_ok=True)
        with open(os.path.join(root, path), "w", encoding="utf-8") as handle:
            handle.write(text)


def walk(root):
    """Every Cargo.toml below the root outside the excluded folders."""
    found = []
    for folder, folders, names in os.walk(root):
        folders[:] = [name for name in folders if name not in EXCLUDED]
        if "Cargo.toml" in names:
            found.append(os.path.relpath(os.path.join(folder, "Cargo.toml"), root).replace(os.sep, "/"))
    return sorted(found)


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
root = tempfile.mkdtemp()
try:
    write(root, table["tree"])
    answers = [walk(root)]
    for step in table["steps"]:
        write(root, step["write"])
        for path in step["remove"]:
            target = os.path.join(root, path)
            shutil.rmtree(target) if os.path.isdir(target) else os.remove(target)
        for source, target in step["rename"]:
            os.makedirs(os.path.dirname(os.path.join(root, target)), exist_ok=True)
            os.rename(os.path.join(root, source), os.path.join(root, target))
        answers.append(walk(root))
    overlay = root + "-overlay"
    shutil.copytree(root, overlay)
    write(overlay, table["overlay"]["write"])
    for path in table["overlay"]["delete"]:
        os.remove(os.path.join(overlay, path))
    answers.append(walk(overlay))
    shutil.rmtree(overlay)
    sys.stdout.write(json.dumps(answers))
finally:
    shutil.rmtree(root)
