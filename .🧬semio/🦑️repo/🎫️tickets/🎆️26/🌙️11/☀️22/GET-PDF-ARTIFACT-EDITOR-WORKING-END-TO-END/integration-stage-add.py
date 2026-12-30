"""Adds live files to STAGE-ALL (with their base) so they can be edited there."""
import json,hashlib,os,shutil,sys
T=os.path.dirname(os.path.abspath(__file__)); A=f"{T}/STAGE-ALL"
m=json.load(open(f"{A}/stage.json"))
for rel in sys.argv[1:]:
    if rel in m["bases"]: print(f"{A}/tree/{rel}"); continue
    b=hashlib.sha256(open(rel,'rb').read()).hexdigest() if os.path.exists(rel) else None
    os.makedirs(os.path.dirname(f"{A}/tree/{rel}"),exist_ok=True)
    if b: shutil.copyfile(rel,f"{A}/tree/{rel}"); shutil.copyfile(rel,f"{A}/base/{b}")
    m["bases"][rel]=b; print(f"{A}/tree/{rel}")
json.dump(m,open(f"{A}/stage.json","w"),indent=1,ensure_ascii=False)
