"""H166: emulate abstractionOwnershipSchemaFields over norm schemas and (MODE=write) add x-semio-state=artifact to every reported field into the stage tree.
usage: [MODE=write] mark-state.py <stage-tree> ; prints the unmarked-field count per schema (reads the staged copy when present, else live)."""
import json,os,sys
ROOT="/Users/ueli/Documents/semio"
BASE="✏️s/🔌️plugins/📕️norm/🗿️artifacts/"
def fields(schema):
    found=[]
    def visit(v):
        if not isinstance(v,dict) or v.get("x-semio-state")=="artifact": return
        for n,f in (v.get("properties") or {}).items():
            if f is False or (isinstance(f,dict) and f.get("x-semio-state")=="artifact"): continue
            found.append((v["properties"],n)); visit(f)
        for k in ("$defs","definitions","patternProperties","dependentSchemas"):
            for f in (v.get(k) or {}).values(): visit(f)
        for k in ("allOf","anyOf","oneOf","prefixItems"):
            if isinstance(v.get(k),list):
                for f in v[k]: visit(f)
        for k in ("items","contains","additionalProperties","then","else"): visit(v.get(k))
    visit(schema);return found
out=sys.argv[1]
for a in sorted(os.listdir(ROOT+"/"+BASE)):
    for t in ("🧬️schema/🔣️.json","🧬️schema/🔺️diff/🔣️.json"):
        rel=BASE+a+"/🏅️standards/🔖️1/🪆️subsets/✳️any/"+t
        if not os.path.exists(os.path.join(ROOT,rel)): continue
        src=os.path.join(out,rel)
        if not os.path.exists(src): src=os.path.join(ROOT,rel)
        text=open(src,encoding="utf8").read();d=json.loads(text);n=len(fields(d))
        print(n,rel[len(BASE):][:60])
        if os.environ.get("MODE")=="write" and n:
            while True:
                fs=fields(d)
                if not fs: break
                for props,name in fs: props[name]=({**props[name],"x-semio-state":"artifact"} if isinstance(props[name],dict) else {"x-semio-state":"artifact"})
            indent=4 if text.startswith('{\n    "') else 2
            dest=os.path.join(out,rel);os.makedirs(os.path.dirname(dest),exist_ok=True)
            open(dest,"w",encoding="utf8").write(json.dumps(d,ensure_ascii=False,indent=indent)+("\n" if text.endswith("\n") else ""))
