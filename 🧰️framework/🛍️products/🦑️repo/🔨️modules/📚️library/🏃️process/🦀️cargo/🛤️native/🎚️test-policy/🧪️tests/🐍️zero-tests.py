import json,re,sys
pattern=re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed;")
rows=json.load(open(sys.argv[1],encoding="utf8"))
out=[]
for row in rows:
    binaries=ran=0
    for line in row["lines"]:
        m=pattern.match(line)
        if m:
            binaries+=1;ran+=int(m.group(1))+int(m.group(2))
    out.append({"name":row["name"],"binaries":binaries,"ran":ran,"zero":binaries>0 and ran==0})
print(json.dumps(out))
