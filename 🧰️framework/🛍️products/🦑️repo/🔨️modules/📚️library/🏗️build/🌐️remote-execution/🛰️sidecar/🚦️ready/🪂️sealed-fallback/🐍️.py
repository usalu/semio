import json,re,sys
schema=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["FallbackPolicy"]["const"];vectors=json.load(open(sys.argv[2],encoding="utf8"))
def choice(v):
    if v["active"]:
        return ("live","returned") if v["probe"] and v["probe"]["clean"] else ("sealed","live")
    crashed=v["crashes"]>=schema["crashesBeforeFallback"] and v["ranMilliseconds"] is not None and v["ranMilliseconds"]<schema["startupMilliseconds"]
    if not crashed or v["probe"] is None or v["probe"]["clean"]:return ("live","live")
    return ("sealed","fallback") if v["snapshot"] else ("live","none")
def reason(output,exit):
    rows=[r.strip() for r in re.split(r"\r?\n",output) if r.strip() and not re.search(schema["excerptPattern"],r.strip())]
    found=next((r for r in rows if re.search(schema["reasonPattern"],r,re.I)),rows[-1] if rows else None)
    text=found if found is not None else schema["texts"]["en"]["unknown"].replace("{exit}",str(exit))
    return text[:schema["maximumReasonCharacters"]]
def text(note,reason_,digest,role="ready",file=""):
    return {lang:schema["texts"][lang][note].replace("{reason}",reason_).replace("{digest}",digest[:12]).replace("{role}",role).replace("{file}",file) for lang in("en","de")}
def failed(v):
    return (not v["present"]) or (v["crashes"]>=schema["crashesBeforeFallback"] and v["ranMilliseconds"] is not None and v["ranMilliseconds"]<schema["startupMilliseconds"])
def patched(record,patch):
    nxt=dict(record)
    if "fallback" in patch:
        if patch["fallback"] is None:nxt.pop("fallback",None)
        else:nxt["fallback"]=patch["fallback"]
    if "generation" in patch:nxt["generation"]=patch["generation"]
    return None if nxt==record else nxt
print(json.dumps({"choices":[dict(zip(("source","note"),choice(v))) for v in vectors["choices"]],"reasons":[reason(v["output"],v["exit"]) for v in vectors["reasons"]],"sealedFailures":[failed(v) for v in vectors["sealedFailures"]],"texts":[text(v["note"],v["reason"],v["digest"],v.get("role","ready"),v.get("file","")) for v in vectors["texts"]],"patches":[patched(v["record"],v["patch"]) for v in vectors["patches"]]},ensure_ascii=False))
