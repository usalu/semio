import json,sys

BEFORE=set("._@+-/")
AFTER=set('/"\\ \t\r\n,]}:')

def replace(text,former):
    out=[];at=0
    while True:
        hit=text.find(former,at)
        if hit<0:break
        end=hit+len(former)
        before=text[hit-1] if hit>0 else ""
        after=text[end] if end<len(text) else ""
        ok=(hit==0 or not(before.isalnum() or before in BEFORE)) and (end==len(text) or after in AFTER)
        out.append(text[at:hit]);out.append("\0" if ok else former);at=end
    out.append(text[at:])
    return "".join(out)

def rebase(value,former,live):
    if isinstance(value,str):
        escaped=json.dumps(former)[1:-1]
        swapped=replace(value,former).replace("\0",live)
        if escaped!=former:swapped=replace(swapped,escaped).replace("\0",json.dumps(live)[1:-1])
        return swapped
    if isinstance(value,list):return [rebase(item,former,live) for item in value]
    if isinstance(value,dict):return {key:rebase(item,former,live) for key,item in value.items()}
    return value

def nested(left,right):
    return (right[len(left):len(left)+1] in("/","\\") and right.startswith(left)) or (left[len(right):len(right)+1] in("/","\\") and left.startswith(right))

cases=json.load(open(sys.argv[1]))["rebase"]
out=[]
for case in cases:
    former,live=case["former"],case["live"]
    if not(former.startswith("/") and live.startswith("/")) or former==live or nested(former,live):out.append(None)
    else:out.append(rebase(case["value"],former,live))
print(json.dumps(out))
