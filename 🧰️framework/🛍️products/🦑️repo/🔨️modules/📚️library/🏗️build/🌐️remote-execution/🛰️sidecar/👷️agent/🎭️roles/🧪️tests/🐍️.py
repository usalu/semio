"""🎭️ Independent oracle of the role-state record of the build agent: checks the records, decides the switches, folds the decisions and judges the readiness state a restarting gate reads, with the standard library only, and prints the results of every section of the shared cases as JSON.
@see ./🧫️cases.json
@see ../🧬️schema/🔣️.json
"""
import json,os,re
HERE=os.path.dirname(os.path.abspath(__file__))
CASES=json.load(open(os.path.join(HERE,"🧫️cases.json"),encoding="utf-8"))
D=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]
P=D["Policy"]["const"]
SWITCHES=set(D["Switch"]["enum"])
LIMIT=9007199254740991

def integer(value,low,high): return type(value) is int and low<=value<=high

def decision(row):
    if not isinstance(row,dict) or not integer(row.get("atMs"),1,LIMIT): return False
    state=row.get("state")
    if state=="started": return set(row)=={"state","atMs"}
    if state=="off": return set(row)=={"state","switch","atMs"} and row["switch"] in SWITCHES
    if state=="failed": return set(row)=={"state","exit","reason","atMs"} and (row["exit"] is None or type(row["exit"]) is int) and isinstance(row["reason"],str) and len(row["reason"])<=P["reasonCharacters"]
    return False

def valid(record):
    if not isinstance(record,dict) or set(record)!={"version","pid","agentVersion","wallMs","roles"}: return False
    if record["version"]!=1 or not integer(record["pid"],1,2147483647) or not integer(record["wallMs"],1,LIMIT): return False
    if not isinstance(record["agentVersion"],str) or not re.fullmatch(r"[0-9A-Za-z._-]{1,64}",record["agentVersion"]): return False
    roles=record["roles"]
    return isinstance(roles,dict) and all(name in P["switches"] and decision(row) for name,row in roles.items())

def switched(role,environment):
    name=P["switches"][role]
    return name if environment.get(name)=="off" else None

def folded(text): return re.sub(r"\s+"," ",text).strip()[:P["reasonCharacters"]]

def following(previous,i):
    d=dict(i["decision"])
    if d["state"]=="failed": d["reason"]=folded(d["reason"])
    own=previous if previous is not None and previous["pid"]==i["pid"] else None
    before=(own or {}).get("roles",{}).get(i["role"])
    if before is not None and {k:v for k,v in before.items() if k!="atMs"}=={k:v for k,v in d.items() if k!="atMs"}: return own
    roles=dict((own or {}).get("roles",{}));roles[i["role"]]=d
    return {"version":1,"pid":i["pid"],"agentVersion":i["agentVersion"],"wallMs":d["atMs"],"roles":roles}

def gate(record,pid,since):
    unknown={"readyState":"unknown","switch":None,"failure":None}
    if not isinstance(record,dict) or record.get("version")!=1 or record.get("pid")!=pid or not isinstance(record.get("roles"),dict): return unknown
    role=record["roles"].get("ready")
    if not isinstance(role,dict) or not integer(role.get("atMs"),-LIMIT,LIMIT) or role["atMs"]<since: return unknown
    if role.get("state")=="started": return {"readyState":"started","switch":None,"failure":None}
    if role.get("state")=="off" and role.get("switch") in SWITCHES: return {"readyState":"off","switch":role["switch"],"failure":None}
    if role.get("state")=="failed" and isinstance(role.get("reason"),str): return {"readyState":"failed","switch":None,"failure":role["reason"][:P["reasonCharacters"]]}
    return unknown

print(json.dumps({
    "records":[valid(row["record"]) for row in CASES["records"]],
    "switches":[switched(row["role"],row["environment"]) for row in CASES["switches"]],
    "next":[following(row["previous"],row["input"]) for row in CASES["next"]],
    "gate":[gate(row["record"],row["pid"],row["sinceMs"]) for row in CASES["gate"]],
},ensure_ascii=False))
