import json,sys
fixture=json.load(open(sys.argv[1],encoding="utf8"))
out=[]
for document in fixture["documents"]:
    value=json.loads(document["text"])
    out.append({"scalars":{k:v for k,v in value.items() if not isinstance(v,(dict,list))},"tables":{name:[[k]+(list(row) if isinstance(row,list) else [row]) for k,row in value[name].items()] for name in document["tables"]}})
print(json.dumps(out,ensure_ascii=False))
