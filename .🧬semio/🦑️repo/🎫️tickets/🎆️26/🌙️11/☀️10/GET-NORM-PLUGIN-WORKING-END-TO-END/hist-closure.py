import sys,importlib.util,os
spec=importlib.util.spec_from_file_location("sba","source-boundary-audit.py");m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
root="/Users/ueli/Documents/semio"
from pathlib import Path;man=Path(sys.argv[1])
info=m.manifest_info(man);cache={}
for g,l,e,t,f in m.units_of(info):
    for allf in ([f],):
        cfg=m.unit_cfg("macos",f,t)
        fs,sz,pr=m.closure(str(e),cfg,cache)
        print(g,l,fs,sz,pr[:2])
for g,l,e,t,f in m.units_of(info):
    if t:
        cfg=m.unit_cfg("macos",f,t)
        c=m.Closure(cfg,{});import os
        e=os.path.normpath(str(e));c.visit(e,os.path.dirname(e),False,e)
        for p,s in sorted(c.files.items(),key=lambda x:-x[1]):print(s,os.path.relpath(p,os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(e))))))
