import json, sqlite3
from pathlib import Path
data=json.loads(Path(__file__).with_name("pdf-playground-cases.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table app(id text, role text, kind text, standard text, subset text)")
for c in data["cases"]:
    d=c["descriptor"]
    outcome="reject"
    if d and d.get("descriptorVersion")==1 and d.get("role")=="plugin" and d.get("packageId")=="semio:stdio-pdf" and d.get("manifest",{}).get("pluginId")=="stdio-pdf":
        db.execute("delete from app")
        for app in d["manifest"]["apps"]:
            a=app["dialect"]
            db.execute("insert into app values(?,?,?,?,?)",(app["id"],app["role"],a["artifactKind"],a["standard"],a["subset"]))
        editor=db.execute("select count(*) from app where id=? and role=? and kind=? and standard=? and subset=?",("s.stdio.pdf@1.7/*#editor","editor","s.stdio.pdf","1.7","*")).fetchone()[0]
        all_view=db.execute("select count(*) from app where id=?",("s.stdio.pdf@1.7/*#viewer",)).fetchone()[0]
        good_view=db.execute("select count(*) from app where id=? and role=? and kind=? and standard=? and subset=?",("s.stdio.pdf@1.7/*#viewer","viewer","s.stdio.pdf","1.7","*")).fetchone()[0]
        if editor==1 and all_view==good_view and all_view<=1: outcome="keep" if good_view else "omit"
    assert outcome==c["expected"],(c["id"],outcome)
print("independent SQLite oracle:",len(data["cases"]),"cases passed")
