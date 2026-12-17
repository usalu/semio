import json,sys
rows=json.load(sys.stdin)
def model(s):
 if s=="reserve": return [],True
 events=["create","attach"]
 if s!="attach-failure":
  events += ["observe","observe"]
  if s not in ("second-observation","reserve-drop"):events += ["format:/dev/disk22"]
 events += ["cleanup"]
 if s not in ("ambiguous-cleanup","changed-cleanup-device","already-inactive"):events += ["detach:/dev/disk22","inactive"]
 if s=="already-inactive":events += ["inactive"]
 return events,s not in ("success","already-inactive")
print(json.dumps({row["id"]:model(row["scenario"]) for row in rows}))
