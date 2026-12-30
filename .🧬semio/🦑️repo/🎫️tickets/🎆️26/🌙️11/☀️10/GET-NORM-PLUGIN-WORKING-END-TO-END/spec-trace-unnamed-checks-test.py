# 🧪️ Rules of the reverse check: `python -B spec-trace-unnamed-checks-test.py <patched generator>`.
import importlib.util,sys,json,os
s=importlib.util.spec_from_file_location('gen',sys.argv[1]); g=importlib.util.module_from_spec(s); s.loader.exec_module(g)
def cov(sel,*lits):
    d={"items":[{"realisation":{"kind":"check","checks":sel}}]}
    return {k:v for k,v in g.coverage("en9",d,[" ".join('"%s"'%l for l in lits)]).items() if v}
eq=lambda a,b:(_ for _ in ()).throw(AssertionError((a,b))) if a!=b else None
eq(cov([".tie"],"en9.5.{}.tie"),{"named":["en9.5.{}.tie"]})
eq(cov(["en9.2.*.shear"],"en9.2.{}.shear","en9.2.{}.pier.{}.shear"),{"named":["en9.2.{}.shear"],"unnamed":["en9.2.{}.pier.{}.shear"]})
eq(cov(["en9.1-1.imposed"],"en9.1-1.{id}.{}"),{"open":["en9.1-1.{id}.{}"]})
eq(cov([".tie"],"en9.integrity.x.{}","en9.pack","en9-climate","en9.input."),{"input":["en9.integrity.x.{}"]})
eq(cov([".tie"],"en9.5.{}.bearing"),{"unnamed":["en9.5.{}.bearing"]})
eq({k:v for k,v in g.coverage("en9",{"items":[]},['"en9.a.real"\n#[cfg(test)]\nmod tests { "en9.a.fake" }']).items() if v},{"unnamed":["en9.a.real"]})
eq(cov([".tie"],"en9-2.6.8","en9.6.n.{article}","en9.3.{id}.{}"),{"open":["en9.3.{id}.{}"],"unnamed":["en9-2.6.8","en9.6.n.{article}"]})
d=json.load(open(os.path.join(g.trace_dir('en1998'),'🔣️.json'),encoding='utf-8')); tx=g.files('en1998')
drop={"BR-17","BR-18","GE-13","GE-14","ST-44"}; e=dict(d,items=[i for i in d["items"] if i["id"] not in drop])
a,b=g.coverage('en1998',d,tx),g.coverage('en1998',e,tx)
print("rules ok; without the five new rows:",sorted(set(b["unnamed"]+b["open"])-set(a["unnamed"]+a["open"])))
