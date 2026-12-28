# The three font events join the explicit arms the list explicit-mutation-arms wrote; ReplaceTextFont stays out of the
# retained inverse and decision, so the compiler reports the missing handling.
ALL=["ImportFontAsset","RemoveFontAsset","ReplaceTextFont"]
SPELLED=json.load(open("/private/tmp/claude-501/s/246139639898/scratchpad/pb/spelled.json",encoding="utf-8"))
def more(names): return "".join("|DrawingMutation::"+n+"(_)" for n in names)
seen=set(); PLAN={}
for f,new in SPELLED:
    if (f,new) in seen: continue
    seen.add((f,new))
    head=new.lstrip("(")
    changed=new
    if "🧳️retained" in f: true,rest=[],ALL[:2]
    elif "🪜️candidate-step" in f and head.startswith("match") and "DuplicateLayer(_) | DrawingMutation::DragLayers" in new: true,rest=ALL[:2],ALL[2:]
    elif "🪜️candidate-step" in f and head.startswith("match"): true,rest=ALL,[]
    elif "🪜️candidate-step" in f and new.count("DrawingMutation::")==15: true,rest=[],[]
    elif "🪜️candidate-step" in f and new.count("DrawingMutation::")==18: true,rest=[],ALL[2:]
    else: true,rest=[],ALL
    if head.startswith("match"):
        if true: i=changed.index(" => true"); changed=changed[:i]+more(true)+changed[i:]
        if rest: i=changed.index(" => false"); changed=changed[:i]+more(rest)+changed[i:]
    elif rest:
        if new.endswith(",_)"): changed=new[:-3]+more(rest)+",_)"
        else: changed=new+more(rest)
    PLAN.setdefault(f,[]).append((new,changed))
def widen(f,i,j,new):
    s=cur(f); a,b=i,j
    while s.count(s[a:b])!=1:
        a=max(0,a-12)
        if a==0: b=min(len(s),b+12)
    emit(f,s[a:b],s[a:i]+new+s[j:b],"font events in the explicit arm")
for f,rows in PLAN.items():
    s=cur(f); spans=[]
    for new,changed in sorted(rows,key=lambda row:-len(row[0])):
        at=s.find(new); found=False
        while at>=0:
            found=True
            if not any(at<b and at+len(new)>a for a,b,_ in spans): spans.append((at,at+len(new),changed if changed!=new else new))
            at=s.find(new,at+1)
        if not found: print("NOT FOUND",f[-60:],new[:80])
    for a,b,changed in sorted(spans,reverse=True):
        if cur(f)[a:b]!=changed: widen(f,a,b,changed)
