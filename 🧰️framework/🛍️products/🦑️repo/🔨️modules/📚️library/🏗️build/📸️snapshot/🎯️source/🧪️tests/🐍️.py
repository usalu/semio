import argparse,hashlib,json,posixpath,sys

def option(argv):
    boundary=argv.index("--") if "--" in argv else len(argv)
    head,tail=argv[:boundary],argv[boundary:]
    parser=argparse.ArgumentParser(add_help=False,allow_abbrev=False,exit_on_error=False)
    parser.add_argument("--source",action="append",choices=["snapshot","live"])
    try:
        known,rest=parser.parse_known_args(head)
    except (argparse.ArgumentError,SystemExit):
        return {"refused":True}
    values=known.source or []
    if len(set(values))>1:
        return {"refused":True}
    return {"remaining":rest+tail,"choice":values[0] if values else None}

def output(root,value):
    if value.startswith("{projectRoot}/"):
        path=posixpath.normpath(posixpath.join(root,value[14:]))
    elif value.startswith("{workspaceRoot}/"):
        path=posixpath.normpath(value[16:])
    else:
        path=posixpath.normpath(value)
    return path

def outputs(root,values):
    resolved=[output(root,value) for value in values]
    if any(path.startswith("..") or path.startswith("/") for path in resolved):
        return None
    return sorted(set(resolved),key=lambda path:path.encode("utf-8"))

def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
publication=fixture["publication"]
print(json.dumps({
    "options":[option(case["argv"]) for case in fixture["options"]],
    "outputs":[outputs(case["owner"]["root"],case["target"].get("outputs",[])) if case.get("expect") else None for case in fixture["plans"]],
    "hashes":{path:digest(text) for path,text in publication["afterLive"].items()},
},ensure_ascii=True))
