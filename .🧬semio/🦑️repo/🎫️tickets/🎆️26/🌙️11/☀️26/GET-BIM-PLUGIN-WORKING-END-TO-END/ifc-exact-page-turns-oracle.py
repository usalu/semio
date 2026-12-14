from pathlib import Path
import json
v=json.loads(Path(__file__).with_name("ifc-exact-page-turns.json").read_text())
for actions in (v["reserve"],v["cancel"]):
    owner="empty";retained=0;vector_capacity=None
    for action in actions:
        if action=="deny-capacity": assert owner=="empty" and retained==0
        elif action=="reserve": assert owner=="empty";owner="raw";retained=v["page"]
        elif action=="deny-copy": assert owner=="raw" and retained==v["page"]
        elif action=="initialize": assert owner=="raw";owner="boxed"
        elif action=="transfer": assert owner=="boxed";owner="vector";vector_capacity=v["page"]
        elif action=="deny-release": assert owner=="raw" and retained==v["page"]
        elif action=="release": assert owner=="raw";owner="empty";retained=0
    if "transfer" in actions: assert owner=="vector" and vector_capacity==v["page"] and retained==v["page"]
    else: assert owner=="empty" and retained==0
print("exact page reserve, denial, initialization, transfer and release model passes")
