"""🐍️ Independent Python oracle of the stage-scoped retry of a failed readiness stage: when a recorded failure lets its stage run again (the back-off holds while the digest of the plan, a resource cause or the stage's own input digest is the one it failed on; a changed stage input retries after the floor, never later than the back-off; any other failure holds nothing). Reads the policy from the schema, the vectors from stdin."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
P=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json")))["definitions"]["Policy"]["const"]
SOURCE=("source-transient","source-in-flux")
def source_code(code):return code in SOURCE
def tree_retries(code):return source_code(code) or code in P["sourceChangeRetryCodes"]
def applies(f,i):
    if f["digest"]==i["digest"]:return True
    if f.get("stage")!=i["stage"]:return False
    if f.get("code") in P["resourceBackoffCodes"]:return True
    return f.get("stageDigest") is not None and f["stageDigest"]==i.get("stageDigest")
def source_retry(f,tree,unchanged):
    code=f.get("code")
    if code is None or not tree_retries(code) or f.get("tree") is None or tree is None or tree["stamp"]==f["tree"] or (unchanged and not source_code(code)):return f["nextAttemptMs"]
    at=f.get("atMs",0);debounced=max(at,tree["changedMs"])+P["sourceTransientDebounceMilliseconds"]
    return min(f["nextAttemptMs"],debounced if source_code(code) else max(debounced,at+P["sourceChangeRetryFloorMilliseconds"]))
def retry(f,i):
    if applies(f,i):return source_retry(f,i.get("tree"),f.get("stageDigest") is not None and f["stageDigest"]==i.get("stageDigest"))
    if f.get("stage")==i["stage"] and f.get("stageDigest") is not None and i.get("stageDigest") is not None and f.get("atMs") is not None:return min(f["nextAttemptMs"],f["atMs"]+P["stageChangeRetryFloorMilliseconds"])
    return None
v=json.load(sys.stdin)
print(json.dumps([retry(c["failure"],c["input"]) for c in v["cases"]]))
