import argparse,hashlib,json,posixpath,re,sys

def option(argv):
    boundary=argv.index("--") if "--" in argv else len(argv)
    head,tail=argv[:boundary],argv[boundary:]
    parser=argparse.ArgumentParser(add_help=False,allow_abbrev=False,exit_on_error=False)
    parser.add_argument("--source",action="append",choices=["snapshot","live"])
    parser.add_argument("--snapshot",action="append",type=lambda value:value if re.fullmatch(r"last|sha256:[a-f0-9]{64}",value) else (_ for _ in ()).throw(argparse.ArgumentTypeError(value)))
    try:
        known,rest=parser.parse_known_args(head)
    except (argparse.ArgumentError,SystemExit):
        return {"refused":True}
    values,pins=known.source or [],known.snapshot or []
    if len(set(values))>1 or len(set(pins))>1:
        return {"refused":True}
    return {"remaining":rest+tail,"choice":values[0] if values else None,"pin":pins[0] if pins else None}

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

def expression(table,family):
    parts=re.split(r"(\{\w+\})",family["name"])
    return re.compile(r"\A"+"".join("(?P<%s>%s)"%(part[1:-1],table["variables"][part[1:-1]]) if re.fullmatch(r"\{\w+\}",part) else re.escape(part) for part in parts)+r"\Z")

def generated(table,case):
    if case.get("declared"):
        return None
    for family in table["families"]:
        match=expression(table,family).search(case["target"]) if family["owner"]==case["owner"] else None
        if match:
            return [sub(output,match.groupdict()) for output in family["outputs"]]
    return None

def sub(output,values):
    return re.sub(r"\{(\w+)\}",lambda found:values.get(found.group(1),found.group(0)),output)

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
families=json.load(open(sys.argv[2],encoding="utf-8"))
publication=fixture["publication"]
def reuse_key(task,roots):
    return hashlib.sha256(json.dumps([task,roots],separators=(",",":"),ensure_ascii=False).encode("utf-8")).hexdigest()[:16]
print(json.dumps({
    "options":[option(case["argv"]) for case in fixture["options"]],
    "outputs":[outputs(case["owner"]["root"],case["target"].get("outputs",[])) if case.get("expect") else None for case in fixture["plans"]],
    "generated":[generated(families,case) for case in fixture["generated"]],
    "keys":[reuse_key(row["task"],row["roots"]) for row in fixture["reuse"]["keys"]],
    "hashes":{path:digest(text) for path,text in publication["afterLive"].items()},
},ensure_ascii=True))
