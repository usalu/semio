"""🐍️ Independent oracle: derives every identity case of 🔣️.json from the plain string-equality rule, with no Rust involved. Run with --check to verify the committed fixture."""
import json,sys,pathlib
base=json.loads((pathlib.Path(__file__).parent.parent/"🔣️identity.json").read_text())
received=[{"document":base["document"],"schema":base["schema"]}]
variants=[("exact",{}),("other-document",{"document":"document-b"}),("other-schema",{"schema":"layout.other"}),("prefix-document",{"document":base["document"][:-1]}),("case-schema",{"schema":base["schema"].upper()}),("empty-document",{"document":""}),("unicode-document",{"document":base["document"]+"源"})]
cases=[]
for name,change in variants:
    expected=dict(base,**change)
    for r in received:
        cases.append({"name":name,"expected":expected,"received":r,"admits":expected["document"]==r["document"] and expected["schema"]==r["schema"]})
out=json.dumps({"base":base,"cases":cases},ensure_ascii=False,indent=2)+"\n"
target=pathlib.Path(__file__).parent/"🔣️.json"
if "--check" in sys.argv:
    sys.exit(0 if target.read_text()==out else 1)
target.write_text(out)
