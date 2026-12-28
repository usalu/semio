import json,pathlib,sys

read=lambda path:json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
request=json.load(sys.stdin)
server=read(request["build"])["remoteExecution"]["server"]
budget=read(request["operations"])["policy"]["budget"]
rows={f'{operation["name"]} {sub["name"]}':sub["remote"]["seconds"] for operation in read(request["catalogue"])["operations"] for sub in operation.get("subcommands",[]) if "remote" in sub and "seconds" in sub["remote"]}
margin=request["vectors"]["marginSeconds"]
out=[]
for case in request["vectors"]["cases"]:
    if case["kind"]=="operation":
        out.append(min(case["declaredSeconds"],budget["maximumSeconds"],rows[case["operation"]])+margin)
    elif case["kind"]=="checkout-test":
        out.append(min(case["seconds"],budget["maximumSeconds"]+margin))
    elif case["seconds"] is None:
        out.append(min(server["defaultActionSeconds"],server["maximumActionSeconds"]))
    else:
        out.append(min(case["seconds"],server["maximumActionSeconds"]))
print(json.dumps(out))
