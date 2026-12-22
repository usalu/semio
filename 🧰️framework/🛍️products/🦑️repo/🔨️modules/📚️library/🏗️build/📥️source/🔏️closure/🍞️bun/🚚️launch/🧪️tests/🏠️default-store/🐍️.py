"""🏠️ Independent model of the loader's contents directory: the variable when set, else the workspace root joined with the sealed cacheDirectory; a case runs exactly when the contents lie in that directory."""
import json,sys,os
cases=json.load(open(sys.argv[1]))["cases"]
out=[]
for c in cases:
    chosen="isolated" if c["variable"] else "default"
    out.append({"id":c["id"],"runs":chosen==c["contentsIn"]})
print(json.dumps(out))
