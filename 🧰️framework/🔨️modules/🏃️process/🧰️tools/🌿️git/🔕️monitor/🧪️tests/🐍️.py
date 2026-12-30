"""🔕️ Independent oracle of `🔣️.json`: the environment git gets, written from git's own rule for `GIT_CONFIG_COUNT`."""
import json,os
rows=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def quiet(given):
    out=dict(given);out.setdefault("GIT_OPTIONAL_LOCKS","0");text=given.get("GIT_CONFIG_COUNT") or "0"
    if not (text.isascii() and text.isdigit() and len(text)<5):return out
    n=int(text);keys=[given.get("GIT_CONFIG_KEY_%d"%i,"").lower() for i in range(n)]
    if "core.fsmonitor" not in keys:out.update({"GIT_CONFIG_COUNT":str(n+1),"GIT_CONFIG_KEY_%d"%n:"core.fsmonitor","GIT_CONFIG_VALUE_%d"%n:"false"})
    return out
print(json.dumps([quiet(row["given"]) for row in rows]))
