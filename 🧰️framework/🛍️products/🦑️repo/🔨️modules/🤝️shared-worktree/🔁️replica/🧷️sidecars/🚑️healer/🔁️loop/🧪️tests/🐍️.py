"""🐍️ Independent oracle of the loop rule of the healer: plays the language-agnostic fixture with the standard library only and prints every mismatch; exit status 1 when there is one.
@see ./🧫️fixtures/🔣️.json
"""
import json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf-8"))
P=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
READY={"loop-stopped","roles-off","restart-ineffective"}
REPLICA={"replica-exhausted","replica-stuck-starting","recovery-failed"}

SYNC={"sync-paused","sync-ineffective"}

def family(state): return "ready" if state in READY else "replica" if state in REPLICA else "sync" if state in SYNC else None

def silent(unmeshed,failure):
    if unmeshed: return "silent-unmeshed"
    text=str(failure or "").lower()
    if "connection refused" in text or "econnrefused" in text: return "silent-gate-down"
    if re.search(r"timed? ?out|no route|unreachable|host is down|network is down|could not resolve|name or service|no answer",text): return "silent-host-off"
    return "silent-unknown"

def sort(i):
    if i["retired"]: return "ok"
    if not i["reachable"]:
        if i["lastHeardMs"] is not None and i["lastHeardMs"]<P["silentAfterMilliseconds"]: return "ok"
        return silent(i["unmeshed"],i["failure"])
    boot=i["status"]["boot"]["state"]
    phase=boot["phase"]
    if phase=="exhausted": return "replica-exhausted"
    if phase=="starting" and boot["ageMs"]>=P["stuckStartingMilliseconds"]: return "replica-stuck-starting"
    paused=((i["status"].get("boot") or {}).get("facts") or {}).get("sync")
    if phase=="running" and paused is not None and paused.get("enabled") is False:
        if paused.get("intent")!="temporary": return "sync-held"
        if paused.get("ageMs") is not None and paused["ageMs"]>=P["syncPausedMilliseconds"]: return "sync-paused"
    age=boot.get("startedAgeMs",0)
    record=age if i["readyAgeMs"] is None else i["readyAgeMs"]
    beat=i["beatAgeMs"]
    if phase=="running" and i["status"]["replicaPid"] is not None and age>=P["recordExpireMilliseconds"] and record>=P["recordExpireMilliseconds"] and beat is not None and beat<P["beatFreshMilliseconds"]: return "loop-stopped"
    return "ok"

def verdict(i):
    now,memory,state=i["nowMs"],i["memory"],sort(i)
    def due(s): return memory is None or memory["state"]!=s or memory["reportedMs"] is None or now-memory["reportedMs"]>=P["operatorHoldMilliseconds"]
    if state=="ok": return ("ok","none",False,0)
    if state.startswith("silent-"): return (state,"operator",due(state),0)
    if state=="sync-held": return (state,"none",False,0)
    fam=family(state)
    inside=memory is not None and family(memory["state"])==fam and memory["firstAttemptMs"] is not None and now-memory["firstAttemptMs"]<P["attemptWindowMilliseconds"]
    attempts=memory["attempts"] if inside else 0
    if state=="loop-stopped" and memory is not None and memory["state"]=="roles-off" and now-memory["atMs"]<P["rolesOffHoldMilliseconds"]:
        return ("roles-off","operator",memory["reportedMs"] is None or now-memory["reportedMs"]>=P["rolesOffHoldMilliseconds"],attempts)
    if attempts>=P["maximumAttempts"]:
        s="restart-ineffective" if fam=="ready" else "sync-ineffective" if fam=="sync" else "recovery-failed"
        return (s,"operator",due(s),attempts)
    if inside and memory["lastAttemptMs"] is not None and now-memory["lastAttemptMs"]<P["cooldownMilliseconds"]: return (state,"wait",False,attempts)
    return (state,"restart-ready" if fam=="ready" else "sync-on" if fam=="sync" else "restart-replica",False,attempts+1)

bad=0
for case in FIXTURE["verdict"]:
    got=verdict(case["input"]);e=case["expected"]
    if got!=(e["state"],e["action"],e["report"],e["attempts"]):
        bad+=1;print(f"{case['name']}: got {got}, expected {e}")
sys.exit(1 if bad else 0)
