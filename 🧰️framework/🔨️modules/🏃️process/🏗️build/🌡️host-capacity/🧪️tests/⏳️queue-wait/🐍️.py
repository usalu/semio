import json,sys
out={}
for case in json.load(sys.stdin):
    ms,progress,lang=case["waitedMilliseconds"],case["progressMilliseconds"],case["language"]
    if ms<progress:
        out[case["name"]]=None;continue
    seconds=int(ms/1000+0.5)
    if lang=="en":
        out[case["name"]]="[capacity] %s waited %d s in the machine queue for memory before it started; that time is not part of the work that follows"%(case["operation"],seconds)
    else:
        out[case["name"]]="[capacity] %s wartete %d s in der Maschinenwarteschlange auf Speicher, bevor es begann; diese Zeit gehört nicht zur folgenden Arbeit"%(case["operation"],seconds)
print(json.dumps(out,ensure_ascii=False))
