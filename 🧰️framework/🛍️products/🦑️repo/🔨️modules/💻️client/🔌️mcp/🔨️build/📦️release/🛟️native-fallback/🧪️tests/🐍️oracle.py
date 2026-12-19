import json,os,sys
rows=json.load(open(os.path.join(os.path.dirname(__file__),"🔣️.json")))
def decide(platform,message,environment):
    return platform=="darwin" and any(refusal in message for refusal in rows["refusals"]) and environment.get("SEMIO_REPO_NATIVE_FALLBACK")!="off"
def path(home,digest):
    return home+"/.cache/semio/native-fallback/"+digest[:12]
def cache_root(home):
    return home+"/.cache/semio/native-fallback/u"
def verdict(lines):
    import re
    cause=re.compile(r"^error(\[E[0-9]+\])?: (?!could not compile|aborting due to|build failed)")
    diagnostic=False;error=False;waited=False;other=False
    for line in lines:
        text=line.strip()
        if error and re.match(r"^\s*--> ",line):diagnostic=True
        if text.startswith("error: linking with"):diagnostic=True
        error=bool(cause.match(text))
        if "[admission-tempfail]" in line:waited=True
        elif "process didn't exit successfully" in line and "(exit status: 75)" not in line:other=True
        elif re.match(r"^error(\[[A-Z][A-Z0-9]*\])?:",line) and not line.startswith("error: could not compile"):other=True
    if diagnostic:return "fail"
    return "tempfail" if waited and not other else "plain"
def active(environment):
    return environment.get("SEMIO_REPO_NATIVE_FALLBACK_CHAIN")!="off" and environment.get("SEMIO_UNIT_CACHE")!="off"
def jobserver(path):
    return {name:"-j --jobserver-auth=fifo:"+path for name in ["CARGO_MAKEFLAGS","MAKEFLAGS"]}
def jobs(idle,cores):
    return min(rows["jobs"]["maximum"],max(rows["jobs"]["floor"],max(1,cores)+(idle if idle is not None and idle>0 else 0)))
for row in rows["jobs"]["cases"]:
    assert jobs(row["idle"],row["cores"])==row["jobs"],row["name"]
for row in rows["jobserver"]:
    assert jobserver(row["path"])==row["variables"]
for row in rows["cacheRoot"]:
    assert cache_root(row["home"])==row["path"]
for row in rows["verdict"]:
    assert verdict(row["lines"])==row["verdict"],row["name"]
for row in rows["chain"]:
    assert active(row["environment"])==row["active"],row["name"]
for row in rows["decisions"]:
    assert decide(row["platform"],row["message"],row["environment"])==row["fallback"],row["name"]
for row in rows["directory"]:
    assert path(row["home"],row["digest"])==row["path"]
print("ok",len(rows["decisions"])+len(rows["directory"])+len(rows["cacheRoot"])+len(rows["verdict"])+len(rows["chain"])+len(rows["jobserver"])+len(rows["jobs"]["cases"]))
