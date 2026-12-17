import json,os,sys
rows=json.load(open(os.path.join(os.path.dirname(__file__),"🔣️.json")))
def decide(platform,message,environment):
    return platform=="darwin" and any(refusal in message for refusal in rows["refusals"]) and environment.get("SEMIO_REPO_NATIVE_FALLBACK")!="off"
def path(home,digest):
    return home+"/.cache/semio/native-fallback/"+digest[:12]
for row in rows["decisions"]:
    assert decide(row["platform"],row["message"],row["environment"])==row["fallback"],row["name"]
for row in rows["directory"]:
    assert path(row["home"],row["digest"])==row["path"]
print("ok",len(rows["decisions"])+len(rows["directory"]))
