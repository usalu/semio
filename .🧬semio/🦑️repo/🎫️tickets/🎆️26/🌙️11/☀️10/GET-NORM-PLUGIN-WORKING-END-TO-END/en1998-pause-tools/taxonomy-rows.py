"""📇️ Taxonomy rows of the EN 1998 mutations the table does not name, read from the Rust leaves and edit rules. usage: rows.py <taxonomy> <mutations> <out>"""
import json,re,sys,pathlib
q,M,out=pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]),pathlib.Path(sys.argv[3])
text=q.read_text(); doc=json.loads(text); R=doc['rows']
have={r['kind'] for r in R if r['artifact']=='🫨️en1998'}
rules=(M/'🧭️edit-rules/🦀️.rs').read_text(); src=str(M/'🧭️edit-rules/🦀️.rs')
events=(M/'🏭️silos-tanks-tank/🛢️shell-events.rs').read_text()
def selectors(s): return [{"kind":"implied"} if m[1]=='Implied' else {"kind":m[1].lower(),"key":m[2]} for m in re.finditer(r'SelectorKey::(\w+)(?:\("(\w+)"\))?',s)]
def edits(kind):
    E=[]
    for m in re.finditer(r'(SetFieldRule|InsertItemRule|IdRemoval) \{ path: "([^"]+)", kind: "%s", selectors: &\[([^\]]*)\], (.*?) \}'%kind,rules):
        f=dict(re.findall(r'(\w+): "([^"]+)"',m[4])); e={"rule":{"SetFieldRule":"set-field","InsertItemRule":"insert-item","IdRemoval":"id-removal"}[m[1]],"path":m[2],"selectors":selectors(m[3]),"source":src}
        if m[1]=='SetFieldRule':
            e["value"]=f["value"]
            a=[{"argument":x[1],"kind":"sibling","value":x[2]} for x in re.finditer(r'SetFieldArgument \{ path: "%s", kind: "%s", argument: "(\w+)", source: SetFieldArgumentSource::Sibling\("(\w+)"\) \}'%(re.escape(m[2]),kind),rules)]
            if a: e["arguments"]=a
        elif m[1]=='InsertItemRule': e|={"index":f["index"],"item":f["item"]} if sys.version_info>=(3,9) else {}
        else: e["id"]=f["id"]
        E.append(e)
    return E
new=[]
for d in sorted(M.iterdir()):
    j=d/'🔣️.json'
    if not j.is_file(): continue
    o=json.loads(j.read_text()); k=o.get('semanticKind')
    if not k or k in have: continue
    t=(d/'🦀️.rs').read_text(); v=o['aggregateVariant']; s=dict(re.findall(r'(verb|entity|kind|record): "([^"]+)"',t))
    if not s:
        m=re.search(r'implementation!\(%s,"([^"]+)","([^"]+)"'%v,events); s={"verb":m[1],"kind":m[2],"record":v}
        s["entity"]=re.search(r'entity:\s*"([^"]+)"',events)[1] if re.search(r'entity:\s*"([^"]+)"',events) else k.split('-',1)[1]
    assert s["kind"]==k; e=edits(k); assert e,k
    new.append({"aggregateVariant":v,"artifact":"🫨️en1998","edits":e,"entity":s["entity"],"kind":k,"module":d.name,"physicalLayout":"direct","record":s["record"],"source":f"🫨️en1998/{d.relative_to(M.parents[5])}/🦀️.rs","standard":"🔖️1","subset":"✳️any","type":v,"verb":s["verb"]})
at=max(i for i,r in enumerate(R) if r['artifact']=='🫨️en1998')+1
assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n'==text or json.dumps(doc,ensure_ascii=False,indent=2)==text,'format'
R[at:at]=new; out.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+('\n' if text.endswith('\n') else ''))
for r in new: print(json.dumps({k:r[k] for k in('kind','verb','entity','record','source')},ensure_ascii=False)[:230],[(e['rule'],e['path'],len(e.get('arguments',[]))) for e in r['edits']])
print(len(new))
