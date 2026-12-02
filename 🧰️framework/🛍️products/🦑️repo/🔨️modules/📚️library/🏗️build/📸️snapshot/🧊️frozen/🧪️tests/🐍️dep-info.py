import json,re,sys

text=open(sys.argv[1],encoding="utf-8").read().replace("\\\n"," ")
sources=set()
for line in text.split("\n"):
    match=re.search(r":(\s|$)",line)
    if not match:
        continue
    for part in line[match.start()+1:].replace("\\ ","\0").split():
        sources.add(part.replace("\0"," "))
print(json.dumps(sorted(sources,key=lambda item:item.encode("utf-8")),ensure_ascii=False))
