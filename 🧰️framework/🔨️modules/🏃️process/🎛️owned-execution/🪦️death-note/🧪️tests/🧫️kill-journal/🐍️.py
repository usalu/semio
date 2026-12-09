#!/usr/bin/env python3
"""🐍️ Independent oracle of the kill journal lines: for every case of `cases.json` (language, now, limit, rows) the list of lines the journal prints, from the texts and kinds of the death note schema. Usage: oracle.py <cases.json> <schema.json>"""
import json,re,sys
cases=json.load(open(sys.argv[1],encoding="utf8"))
schema=json.load(open(sys.argv[2],encoding="utf8"))["definitions"]
policy,texts=schema["Policy"]["const"],schema["Texts"]["const"]
def fill(text,values):return re.sub(r"\{(\w+)\}",lambda m:str(values.get(m.group(1),"")),text)
def kind(reason):
    for pattern,name in policy["reasonKinds"]:
        if re.search(pattern,reason):return name
    return "other"
out=[]
for case in cases:
    text=texts[case["language"]]
    hours=policy["killJournalRetentionMilliseconds"]//3600000
    rows=case["rows"]
    if not rows:out.append([fill(text["journalEmpty"],{"hours":hours})]);continue
    newest=[fill(text["journalRow"],{"reason":r["reason"],"kind":kind(r["reason"]),"signal":r.get("signal","?"),"target":r.get("target","?"),"pid":r["pid"],"seconds":(case["now"]-r["at"]+500)//1000}) for r in rows[:case["limit"]]]
    out.append([fill(text["journal"],{"count":len(rows),"hours":hours,"rows":"; ".join(newest)})])
print(json.dumps(out,ensure_ascii=False,separators=(",",":")))
