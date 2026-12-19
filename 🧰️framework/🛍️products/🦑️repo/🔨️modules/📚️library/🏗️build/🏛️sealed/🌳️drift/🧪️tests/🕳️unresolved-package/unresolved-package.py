import json, sys

def paths(specifier, origin):
    parts = specifier.split("/")
    name = "/".join(parts[:2] if specifier.startswith("@") else parts[:1])
    directories = [part for part in origin.split("/") if part not in ("", ".")]
    return ["/".join(directories[:len(directories) - index] + ["node_modules", name]) for index in range(len(directories))] + ["node_modules/" + name]

if __name__ == "__main__":
    print(json.dumps([paths(row["specifier"], row["from"]) for row in json.load(open(sys.argv[1], encoding="utf8"))]))
