import sys
base="/private/tmp/claude-501/s/246139639898/scratchpad/pb/"
space={"__name__":"gen"}
exec(open(base+"gen.py").read(),space)
for name in sys.argv[1:]:
    body="\n".join(l for l in open(base+name).read().split("\n") if not l.startswith("exec(open('/private") and l!="done()")
    exec(body,space)
space["done"]()
if True:
    import pickle
    V=space["V"]; out=dict(V["overlay"])
    for k,v in V["new"].items():
        if v[1] is not None: out.setdefault(k,v[1])
    out.update(space["state"])
    pickle.dump(out,open(base+"final.pkl","wb"))
    json_out={space["R"]+k:v for k,v in out.items() if k.endswith((".ts",".json",".sql"))}
    import json; json.dump(json_out,open(base+"final.json","w"),ensure_ascii=False)
