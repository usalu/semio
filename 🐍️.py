import json,re,sys
def follow(messages,faults):
    rows=[]
    for m in messages:
        roots=sorted(set(re.findall(r"Build owner manifest absent: (.+?)/(?:Cargo\.toml|[^/\s]*project\.json) \(required by",m)))
        rows.append({"roots":roots,"fault":any(m.startswith(p) for p in faults)})
    return rows
a=json.loads(sys.argv[1])
print(json.dumps(follow(a["messages"],a["prefixes"])))
