import hashlib,json,posixpath,re,sys

def sha(text):
    return None if text is None else hashlib.sha256(text.encode("utf-8")).hexdigest()

def safe(path,roots):
    if path=="" or path.startswith("/") or re.search(r"[\\:\x00]",path):
        return False
    parts=path.split("/")
    if any(part in ("","..",".") for part in parts):
        return False
    return len(parts)==1 or parts[0] in roots

def decision(case,roots):
    if not safe(case["path"],roots):
        return "refused"
    after,live,capture=sha(case["snapshot"]),sha(case["live"]),sha(case["capture"])
    if live==after:
        return "same"
    if live is None:
        return "publish" if capture is None else "conflict"
    return "publish" if capture is not None and live==capture else "conflict"

def switch(environment,update):
    return update["environment"] if environment.get(update["environment"])==update["enabled"] else None

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
update=json.load(open(sys.argv[3],encoding="utf-8"))["definitions"]["Switch"]["const"]
print(json.dumps({"decisions":[decision(case,fixture["roots"]) for case in fixture["cases"]],"switches":[switch(row["environment"],update) for row in fixture["switches"]]},ensure_ascii=True))
