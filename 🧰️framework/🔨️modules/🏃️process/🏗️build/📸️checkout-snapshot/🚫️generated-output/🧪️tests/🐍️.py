import json,sys
"""Independent recomputation of the generated output directory verdict of `checkout-generated-output-v1`: a path is omitted when its trailing segments equal a shape, `*` standing for any one segment. Reads the fixture from argv[1], prints one JSON list of booleans."""
def omitted(path,shapes):
    parts=path.split("/")
    for shape in shapes:
        n=len(shape)
        if len(parts)>=n and all(s=="*" or s==p for s,p in zip(shape,parts[len(parts)-n:])):return True
    return False
fixture=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([omitted(row["path"],fixture["shapes"]) for row in fixture["paths"]]))
