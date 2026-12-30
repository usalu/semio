import json,sqlite3
from pathlib import Path
observed=json.loads((Path(__file__).parent/"🗑️generated/compare-evidence/observed.json").read_text())
db=sqlite3.connect(":memory:")
words={"en":("Text changed","Page added","The text of both documents is the same.","Comparing…"),"de":("Text geändert","Seite hinzugefügt","Der Text beider Dokumente ist gleich.","Vergleich läuft…")}
for item in observed:
    case,rows=item["case"],item["rows"]
    lang,mode=case["lang"],case["mode"]
    status=mode=="compare-status"
    labels=[]
    if status: labels.append("comparison announces bounded work and retires its status")
    labels+=["comparison names the changed word and the added page, as difflib does","activating a difference highlights it on the page"]
    if status: labels.append("comparison announces bounded work and retires its status")
    labels+=["comparing a document with itself reports no difference"]
    expected=[lang+": "+x for x in labels]+[lang+" compare: no console errors beyond known noise"]
    raw=json.dumps(rows,ensure_ascii=False)
    actual=db.execute("""select json_array_length(?) = json_array_length(?) and
      not exists(select 1 from json_each(?) r
      where json_extract(r.value,'$.step') != json_extract(?, '$['||r.key||']')
        or json_extract(r.value,'$.pass') is not 1 or json_type(r.value,'$.evidence') != 'object')""",
      (raw,json.dumps(expected),raw,json.dumps(expected))).fetchone()[0]==1
    if actual:
      changed=rows[1 if status else 0]["evidence"];same=rows[4 if status else 2]["evidence"];console=rows[-1]["evidence"];w=words[lang]
      actual=all(x in changed.get("report","") for x in (w[0],w[1],"brown","red")) and all(x in changed.get("difflib","") for x in ("brown","red","replace","insert")) and w[2] in same.get("report","") and console.get("faults")==[] and isinstance(console.get("intended"),list)
    if actual and status:
      for i,file in ((0,"earlier.pdf"),(3,"later.pdf")):
        e=rows[i]["evidence"];seen=e.get("observed",[])
        actual=actual and e.get("file")==file and e.get("absentAtStart") is True and e.get("retired") is True and bool(seen) and all(x.get("count")==1 and x.get("idleMessage") is False for x in seen) and any(x.get("text")==words[lang][3] and x.get("visible") is True and (x.get("live")=="polite" or x.get("role")=="status") for x in seen)
    assert bool(actual)==item["actual"]==case["expected"],case["id"]
print("SQLite independent comparison evidence:",len(observed),"cases passed")
