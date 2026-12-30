if "walk" in data:
    import os
    found = set()
    generations = os.path.realpath(os.path.join(data["walk"]["store"], "j"))
    for root in data["walk"]["roots"]:
        for folder, folders, names in os.walk(root, followlinks=False):
            for name in folders + names:
                path = os.path.join(folder, name)
                if os.path.islink(path):
                    target = os.path.normpath(os.path.join(os.path.realpath(folder), os.readlink(path)))
                    if target.startswith(generations + os.sep):
                        found.add(target[len(generations) + 1:].split(os.sep)[0])
    print(json.dumps(sorted(found)))
    sys.exit(0)
