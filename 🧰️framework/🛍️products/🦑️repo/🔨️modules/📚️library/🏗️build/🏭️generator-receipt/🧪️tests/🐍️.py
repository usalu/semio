import base64,hashlib,json,sys
fixture=json.load(sys.stdin)
def sha(data):
    return hashlib.sha256(data).hexdigest()
def blob(value):
    return base64.b64decode(value["base64"]) if "base64" in value else value["utf8"].encode("utf-8")
def digest(case):
    files={name:blob(value) for name,value in case["files"].items()}
    directories=set(case.get("dirs",[]))
    for name in files:
        parts=name.split("/")
        for count in range(1,len(parts)):
            directories.add("/".join(parts[:count]))
    facts={}
    for path in case["paths"]:
        if path in files:
            facts[path]=sha(files[path])
        elif path in directories:
            facts[path]="directory"
            if case["recurse"]:
                for name,data in files.items():
                    if name.startswith(path+"/"):
                        facts[name]=sha(data)
                for directory in directories:
                    if directory.startswith(path+"/"):
                        facts[directory]="directory"
    lines="".join(name+"\x00"+fact+"\n" for name,fact in sorted(facts.items(),key=lambda row:row[0].encode("utf-8")))
    return sha(lines.encode("utf-8"))
sys.stdout.buffer.write(json.dumps([digest(case) for case in fixture["digest"]]).encode("ascii"))
