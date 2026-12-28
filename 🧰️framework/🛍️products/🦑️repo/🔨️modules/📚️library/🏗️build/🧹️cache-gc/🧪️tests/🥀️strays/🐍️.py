"""🥀️ Independent model of the stray cache roots: every entry of a `.cache` or `.r` folder below a member directory is to be named; folders of installed packages, git, tickets, links and mounted roots are not. Takes the workspace and the mount points, prints the entries."""
import json, os, sys

workspace, mounts = sys.argv[1], sys.argv[2:]
found = []
for directory, names, _ in os.walk(workspace):
    relative = os.path.relpath(directory, workspace).replace(os.sep, "/")
    names[:] = [name for name in names if name not in (".git", "node_modules", ".semio-tickets") and not os.path.islink(os.path.join(directory, name))]
    for name in list(names):
        if name not in (".cache", ".r"):
            continue
        names.remove(name)
        root = os.path.join(directory, name)
        if relative == "." or any(point.startswith(root + os.sep) or point == root for point in mounts):
            continue
        found += [os.path.relpath(os.path.join(root, entry), workspace).replace(os.sep, "/") for entry in os.listdir(root)]
print(json.dumps(sorted(found)))
