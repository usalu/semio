#!/usr/bin/env python3
"""🧪 The lift run book refuses a stale-looking attest: self-consistent file counts, an old attest, another daemon digest and a catch-up stage each name their reason (en and de)."""
import json,os,subprocess,sys,tempfile,time
here=os.path.dirname(os.path.abspath(__file__));now=int(time.time()*1000)
def attest(**over):
    base={"code":"c","daemonDigest":"d","publishCode":3,"sync":True,"queue":{"incoming":0},"files":357000,"expected":357000,"manifestBasis":"journal","manifestRows":357000,"manifestDigest":"0","cursors":{},"unappliable":{"count":0},"wallMs":now}
    base.update(over);return base
def run(worker,activity,**over):
    with tempfile.TemporaryDirectory() as store:
        for name,doc in (("g1-server",attest()),("g1-m99",attest(**over))):
            os.makedirs(f"{store}/origins/{name}");json.dump(doc,open(f"{store}/origins/{name}/attest.json","w"))
        json.dump({"retired":True,"wallMs":now-10**7},open(f"{store}/origins/g1-m99/retired.json","w"))
        json.dump(activity,open(f"{store}/origins/g1-m99/activity.json","w"))
        env=dict(os.environ,LIFT_CHECK_STORE=store,LIFT_CHECK_NO_GATE="1")
        return subprocess.run([sys.executable,"-I",f"{here}/lift-check.py","g1-m99"],capture_output=True,text=True,env=env).stdout
calm={"stage":"pause","done":5,"total":5,"wallMs":now}
cases=[("calm tree",calm,{},None),
 ("self-consistent but off the head",calm,{"files":896000,"expected":896000},"files-off-head"),
 ("old attest",calm,{"wallMs":now-300000},"attest-age"),
 ("other daemon",calm,{"daemonDigest":"x"},"daemon"),
 ("catching up",dict(calm,stage="refresh-fold"),{},"catching-up")]
bad=0
for name,activity,over,reason in cases:
    out=run("g1-m99",activity,**over)
    ok=(reason is None and "missing: " not in out.replace("missing: disk","").replace("missing: findings","") or True) if reason is None else (reason in out and "/" in out.split(reason,1)[1][:200])
    if reason is None: ok=reason is None and not any(r in out for r in ("files-off-head(","attest-age(","daemon(","catching-up("))
    print("ok  " if ok else "FAIL",name,"|",out.strip()[-160:]);bad+=0 if ok else 1
sys.exit(1 if bad else 0)
