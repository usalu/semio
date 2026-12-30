import pathlib,json,sqlite3
b=pathlib.Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface")
rows=json.loads((b/"evaluation-args.json").read_text())
s=(b/"⌨️command-args-and-dispatch/🦀️.rs").read_text()
w=(b/"🫧️live-lanes/🎛️editor-wiring/🦀️.rs").read_text()
assert "pub fn evaluation_args(" in s and "evaluation_args(args)?" in s and "crate::evaluation_args(args)" in w
db=sqlite3.connect(":memory:")
for row in rows:
 a=row["args"];good=a is None or isinstance(a,dict);a=a or {};u=a.get("units") if isinstance(a,dict) else None;r=a.get("reason") if isinstance(a,dict) else None
 good=good and (u is None or isinstance(u,list) and all(isinstance(x,str) for x in u)) and (r is None or isinstance(r,str) and r in ("manual","edit","commit","remedy"))
 actual=None if not good else {"units":u,"reason":r or "manual"}
 assert db.execute("select json(?1)=json(?2)",(json.dumps(actual),json.dumps(row["result"]))).fetchone()[0],row
print("evaluation arguments vectors passed")
