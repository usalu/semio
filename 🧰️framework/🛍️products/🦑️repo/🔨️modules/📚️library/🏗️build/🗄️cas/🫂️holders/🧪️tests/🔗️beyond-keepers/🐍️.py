import json, sys

def beyond(links, keepers):
    return (links, False) if links <= 1 else (links - keepers, True)

print(json.dumps([list(beyond(c["links"], c["keepers"])) for c in json.load(open(sys.argv[1], encoding="utf8"))]))
