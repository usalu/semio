import json,sys
worlds=json.load(sys.stdin)
out=[]
for world in worlds:
    deps={t["id"]:t["dependsOn"] for t in world["tasks"]}
    def walk(targets):
        order=[];seen=set()
        def visit(task):
            if task in seen:return
            seen.add(task)
            for dep in sorted(deps[task]):
                visit(dep)
            order.append(task)
        for target in sorted(targets):visit(target)
        return order
    out.append(walk(world["targets"]))
print(json.dumps(out))
