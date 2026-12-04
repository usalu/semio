import json
import os
S=[]
READY="(async()=>String(window.__h&&window.__h.ready()))()"
def step(name,body,**kw):
    d={"name":name,"js":"(async()=>{const h=window.__h;"+body+"})()"};d.setdefault("settleMs",300);d.update(kw);S.append(d)
def wait():
    S.append({"name":"wait for the initial document","js":"(async()=>'w')()","until":READY,"timeoutMs":420000,"settleMs":2000})
def save(name):
    if not os.environ.get("PROCESS_BROWSER_FIXTURE_DIRECTORY"):
        with open(name, "w", encoding="utf-8") as target:
            json.dump(S, target, ensure_ascii=False, indent=1)
