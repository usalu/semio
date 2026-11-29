import os,subprocess,sys
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
S=os.path.join(ROOT,T,"🧰️scripts/H222")
stage=sys.argv[2];out_list=sys.argv[1]
env=dict(os.environ,H222_GROUPS='["l"]',H222_TESTS="l:📥️inputs/🧪️tests/🟦️.ts")
subprocess.run(["python3",S+"/make-proof.py",out_list,stage],check=True,cwd=ROOT,env=env)
tmpl=open(S+"/e2e.ts.tmpl",encoding="utf8").read()
base=os.path.join(S,"proof/l")
def emit(rel,imp,gates):
    p=os.path.join(base,rel);os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,"w",encoding="utf8").write(tmpl.replace("__IMPORT__",imp).replace("__GATES__",gates))
    return os.path.relpath(p,ROOT)
a=emit("🧪️e2e/🟦️.ts",'import * as staged from "../🔬️gates/🟦️.ts";',"const gates=staged;")
b=emit("🔴️control/🟦️.ts",'',"const gates=await import(join(root,land));")
with open(out_list,"a") as f: f.write(a+"\n"+b+"\n")
