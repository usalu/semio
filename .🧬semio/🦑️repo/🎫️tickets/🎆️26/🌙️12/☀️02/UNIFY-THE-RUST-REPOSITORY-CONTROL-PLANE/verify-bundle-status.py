"""🎫️ Verify the public bundle selection against the ownership of a ticket's physical files."""
import json,sqlite3,sys,subprocess,tempfile
from pathlib import Path
binary,fixture,generated=map(Path,sys.argv[1:])
data=json.loads(fixture.read_text())
with tempfile.TemporaryDirectory(dir=generated,prefix="bundles-") as work:
    root=Path(work)
    for row in data["entries"]:
        path=root/row["path"];path.parent.mkdir(parents=True,exist_ok=True);path.write_text(row["content"])
    db=sqlite3.connect(":memory:")
    db.execute("create table owners(name,root)")
    db.executemany("insert into owners values(?,?)",[(r["name"],r["root"]) for r in data["bundles"]])
    for i,(state,source) in enumerate([("open",data["lookup"][0]["path"]),("closed",data["lookup"][1]["path"]),("open",data["lookup"][3]["path"])]):
        p=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️01"/("TEST-"+str(i))/"🎫️ticket.json"
        p.parent.mkdir(parents=True,exist_ok=True)
        p.write_text(json.dumps({"title":"Probe","status":state,"interactions":[{"kind":"ticket.open","date":"2026-12-01 09:00:00","files":[{"path":source}]}]}))
    physical=data["lookup"][0]["path"].removeprefix("./")
    owner=db.execute("select name from owners where ?=root or ? like root||'/%' order by length(root) desc limit 1",(physical,physical)).fetchone()[0]
    for row in data["bundles"]:
        bundle=root/row["root"]
        if row["name"]=="repo/mcp": (bundle/"ABOUT.md").write_text("MCP")
    wanted={"--only-code":{"repo/mcp","nested/interface"},"--only-docs":{"repo/mcp"},"--no-docs":{"repo/cli","nested/interface"}}
    for flag,expected in wanted.items():
        res=subprocess.run([binary,"--repo",root,"bundle","list",flag,"--json"],capture_output=True,text=True,timeout=10)
        assert res.returncode==0,res.stderr
        names={json.loads(line)["bundle"]["name"] for line in res.stdout.splitlines()}
        assert names==expected,(flag,names,expected)
    for flag in ["open","closed"]:
        res=subprocess.run([binary,"--repo",root,"bundle","list","--"+flag,"--json"],capture_output=True,text=True,timeout=10)
        assert res.returncode==0,res.stderr
        names={r["name"] for r in data["bundles"] if '"'+r["name"]+'"' in res.stdout}
        expected={owner} if flag=="open" else {r["name"] for r in data["bundles"]}-{owner}
        assert names==expected,(flag,names,expected,res.stdout[:500])
        print(flag,sorted(names))
